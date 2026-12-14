use std::sync::Arc;
use std::sync::Mutex;

use alacritty_terminal::event::Event as TermEvent;
use alacritty_terminal::event::EventListener;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::Column;
use alacritty_terminal::index::Line;
use alacritty_terminal::term::Config as TermConfig;
use alacritty_terminal::term::Term;
use alacritty_terminal::term::cell::Flags as CellFlags;
use alacritty_terminal::vte::ansi;
use bytes::Bytes;
use containerium_core::i18n::gettext;
use containerium_core::rt::Promise;
use containerium_engine::Engine;
use containerium_engine::opts::ExecCreateOpts;
use futures::AsyncWriteExt;
use futures::StreamExt;
use futures::future;
use gpui::ClipboardItem;
use gpui::Context;
use gpui::FocusHandle;
use gpui::Focusable;
use gpui::Hsla;
use gpui::IntoElement;
use gpui::KeyDownEvent;
use gpui::ParentElement;
use gpui::Render;
use gpui::SharedString;
use gpui::Styled;
use gpui::Task;
use gpui::Window;
use gpui::div;
use gpui::prelude::*;
use gpui::px;
use gpui::rgb;
use gpui_component::ActiveTheme;
use gpui_component::Sizable;
use gpui_component::button::Button;
use gpui_component::button::ButtonVariants;
use gpui_component::h_flex;
use gpui_component::tag::Tag;
use gpui_component::v_flex;

#[derive(Debug)]
enum ExecInput {
    Data(Vec<u8>),
    Resize { columns: usize, rows: usize },
    Terminate,
}

#[derive(Clone)]
struct TermDimensions {
    columns: usize,
    screen_lines: usize,
}

impl Dimensions for TermDimensions {
    fn total_lines(&self) -> usize {
        self.screen_lines
    }

    fn screen_lines(&self) -> usize {
        self.screen_lines
    }

    fn columns(&self) -> usize {
        self.columns
    }
}

#[derive(Clone)]
struct TermEventProxy;

impl EventListener for TermEventProxy {
    fn send_event(&self, _event: TermEvent) {}
}

pub struct TerminalEntity {
    engine: Engine,
    container_id: String,
    focus_handle: FocusHandle,
    term: Arc<Mutex<Term<TermEventProxy>>>,
    processor: Arc<Mutex<ansi::Processor>>,
    tx_input: Option<tokio::sync::mpsc::UnboundedSender<ExecInput>>,
    cols: usize,
    rows: usize,
    font_scale: f32,
    connected: bool,
    error: Option<String>,
    _io_task: Option<Task<()>>,
}

impl Focusable for TerminalEntity {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Drop for TerminalEntity {
    fn drop(&mut self) {
        if let Some(tx) = &self.tx_input {
            let _ = tx.send(ExecInput::Terminate);
        }
    }
}

impl TerminalEntity {
    pub fn new(
        engine: Engine,
        container_id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let cols = 96;
        let rows = 28;
        let dims = TermDimensions {
            columns: cols,
            screen_lines: rows,
        };
        let term = Arc::new(Mutex::new(Term::new(
            TermConfig::default(),
            &dims,
            TermEventProxy,
        )));
        let processor = Arc::new(Mutex::new(ansi::Processor::new()));
        let focus_handle = cx.focus_handle();
        focus_handle.focus(window, cx);

        let mut entity = Self {
            engine,
            container_id,
            focus_handle,
            term,
            processor,
            tx_input: None,
            cols,
            rows,
            font_scale: 1.0,
            connected: false,
            error: None,
            _io_task: None,
        };
        entity.connect(cx);
        entity
    }

    pub fn connect(&mut self, cx: &mut Context<Self>) {
        if let Some(tx) = self.tx_input.take() {
            let _ = tx.send(ExecInput::Terminate);
        }

        let dims = TermDimensions {
            columns: self.cols,
            screen_lines: self.rows,
        };
        if let Ok(mut t) = self.term.lock() {
            *t = Term::new(TermConfig::default(), &dims, TermEventProxy);
        }

        let (tx_output, mut rx_output) = tokio::sync::mpsc::channel::<Bytes>(32);
        let (tx_input, mut rx_input) = tokio::sync::mpsc::unbounded_channel::<ExecInput>();
        self.tx_input = Some(tx_input);
        self.connected = true;
        self.error = None;

        let engine = self.engine.clone();
        let cid = self.container_id.clone();
        let cols = self.cols;
        let rows = self.rows;

        Promise::new(async move {
            let container = engine.containers().get(cid);
            let exec = container
                .create_exec(ExecCreateOpts {
                    attach_stderr: Some(true),
                    attach_stdout: Some(true),
                    attach_stdin: Some(true),
                    tty: Some(true),
                    command: vec!["/bin/sh".to_owned()],
                })
                .await?;

            let (mut reader, mut writer) = exec
                .start(true)
                .await?
                .into_attached()
                .ok_or_else(|| anyhow::anyhow!("TTY is not attached"))?
                .split();

            let _ = exec.resize(cols, rows).await;

            loop {
                match future::select(Box::pin(rx_input.recv()), reader.next()).await {
                    future::Either::Left((buf, _)) => match buf {
                        Some(ExecInput::Data(data)) => {
                            if writer.write_all(&data).await.is_err() {
                                break;
                            }
                        }
                        Some(ExecInput::Resize { columns, rows }) => {
                            let _ = exec.resize(columns, rows).await;
                        }
                        Some(ExecInput::Terminate) | None => break,
                    },
                    future::Either::Right((chunk, _)) => match chunk {
                        Some(Ok(chunk)) => {
                            if tx_output.send(chunk.into()).await.is_err() {
                                break;
                            }
                        }
                        Some(Err(err)) => return Err(err),
                        None => break,
                    },
                }
            }

            let _ = writer.write_all(&[3]).await;
            let _ = writer.write_all(&[4]).await;
            anyhow::Ok(())
        })
        .spawn();

        let term = self.term.clone();
        let processor = self.processor.clone();
        let task = cx.spawn(async move |this, cx| {
            while let Some(buf) = rx_output.recv().await {
                if let (Ok(mut term), Ok(mut proc)) = (term.lock(), processor.lock()) {
                    proc.advance(&mut *term, &buf);
                }
                if this.update(cx, |_this, cx| cx.notify()).is_err() {
                    return;
                }
            }
            let _ = this.update(cx, |this, cx| {
                this.connected = false;
                cx.notify();
            });
        });

        self._io_task = Some(task);
        cx.notify();
    }

    fn send_bytes(&self, bytes: Vec<u8>) {
        if let Some(tx) = &self.tx_input {
            let _ = tx.send(ExecInput::Data(bytes));
        }
    }

    fn resize_if_needed(&mut self, cols: usize, rows: usize) {
        let cols = cols.max(20);
        let rows = rows.max(6);
        if cols != self.cols || rows != self.rows {
            self.cols = cols;
            self.rows = rows;
            let dims = TermDimensions {
                columns: cols,
                screen_lines: rows,
            };
            if let Ok(mut t) = self.term.lock() {
                t.resize(dims);
            }
            if let Some(tx) = &self.tx_input {
                let _ = tx.send(ExecInput::Resize {
                    columns: cols,
                    rows,
                });
            }
        }
    }

    fn copy_screen_text(&self, cx: &mut Context<Self>) {
        if let Ok(term) = self.term.lock() {
            let mut out = String::new();
            let grid = term.grid();
            for line_idx in 0..self.rows {
                let line = Line(line_idx as i32);
                let mut row_str = String::new();
                for col_idx in 0..self.cols {
                    row_str.push(grid[line][Column(col_idx)].c);
                }
                out.push_str(row_str.trim_end());
                out.push('\n');
            }
            cx.write_to_clipboard(ClipboardItem::new_string(out.trim_end().to_owned()));
        }
    }

    fn paste_from_clipboard(&self, cx: &mut Context<Self>) {
        if let Some(item) = cx.read_from_clipboard()
            && let Some(text) = item.text()
        {
            self.send_bytes(text.into_bytes());
        }
    }

    fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mods = &event.keystroke.modifiers;
        let key = event.keystroke.key.as_str();

        if mods.control && mods.shift {
            if key.eq_ignore_ascii_case("c") {
                self.copy_screen_text(cx);
                cx.stop_propagation();
                return;
            } else if key.eq_ignore_ascii_case("v") {
                self.paste_from_clipboard(cx);
                cx.stop_propagation();
                return;
            }
        }

        if mods.control && !mods.alt {
            match key {
                "=" | "+" => {
                    self.font_scale = (self.font_scale + 0.1).min(2.2);
                    cx.notify();
                    cx.stop_propagation();
                    return;
                }
                "-" => {
                    self.font_scale = (self.font_scale - 0.1).max(0.6);
                    cx.notify();
                    cx.stop_propagation();
                    return;
                }
                "0" => {
                    self.font_scale = 1.0;
                    cx.notify();
                    cx.stop_propagation();
                    return;
                }
                _ => {}
            }

            if key.len() == 1 {
                let ch = key.chars().next().unwrap().to_ascii_lowercase();
                if ch.is_ascii_lowercase() {
                    let ctrl_byte = (ch as u8) - b'a' + 1;
                    self.send_bytes(vec![ctrl_byte]);
                    cx.stop_propagation();
                    return;
                }
            }
        }

        let seq: Option<&[u8]> = match key {
            "enter" => Some(b"\r"),
            "backspace" => Some(b"\x7f"),
            "tab" => Some(b"\t"),
            "escape" => Some(b"\x1b"),
            "up" => Some(b"\x1b[A"),
            "down" => Some(b"\x1b[B"),
            "right" => Some(b"\x1b[C"),
            "left" => Some(b"\x1b[D"),
            "home" => Some(b"\x1b[H"),
            "end" => Some(b"\x1b[F"),
            "pageup" => Some(b"\x1b[5~"),
            "pagedown" => Some(b"\x1b[6~"),
            "delete" => Some(b"\x1b[3~"),
            "insert" => Some(b"\x1b[2~"),
            "space" => Some(b" "),
            _ => None,
        };

        if let Some(bytes) = seq {
            self.send_bytes(bytes.to_vec());
            cx.stop_propagation();
        } else if let Some(key_char) = &event.keystroke.key_char
            && !mods.control
            && !mods.platform
        {
            self.send_bytes(key_char.as_bytes().to_vec());
            cx.stop_propagation();
        }
    }
}

fn ansi_color_to_hsla(
    color: alacritty_terminal::vte::ansi::Color,
    default_fg: Hsla,
    default_bg: Hsla,
    is_fg: bool,
) -> Hsla {
    use alacritty_terminal::vte::ansi::Color;
    use alacritty_terminal::vte::ansi::NamedColor;

    match color {
        Color::Spec(c) => rgb(((c.r as u32) << 16) | ((c.g as u32) << 8) | (c.b as u32)).into(),
        Color::Named(named) => match named {
            NamedColor::Foreground => default_fg,
            NamedColor::Background => default_bg,
            NamedColor::Black => rgb(0x1e1e2e).into(),
            NamedColor::Red => rgb(0xf38ba8).into(),
            NamedColor::Green => rgb(0xa6e3a1).into(),
            NamedColor::Yellow => rgb(0xf9e2af).into(),
            NamedColor::Blue => rgb(0x89b4fa).into(),
            NamedColor::Magenta => rgb(0xcba6f7).into(),
            NamedColor::Cyan => rgb(0x94e2d5).into(),
            NamedColor::White => rgb(0xcdd6f4).into(),
            NamedColor::BrightBlack => rgb(0x585b70).into(),
            NamedColor::BrightRed => rgb(0xf38ba8).into(),
            NamedColor::BrightGreen => rgb(0xa6e3a1).into(),
            NamedColor::BrightYellow => rgb(0xf9e2af).into(),
            NamedColor::BrightBlue => rgb(0x89b4fa).into(),
            NamedColor::BrightMagenta => rgb(0xcba6f7).into(),
            NamedColor::BrightCyan => rgb(0x94e2d5).into(),
            NamedColor::BrightWhite => rgb(0xffffff).into(),
            _ => {
                if is_fg {
                    default_fg
                } else {
                    default_bg
                }
            }
        },
        Color::Indexed(idx) => {
            let base = match idx {
                0 => 0x1e1e2e,
                1 => 0xf38ba8,
                2 => 0xa6e3a1,
                3 => 0xf9e2af,
                4 => 0x89b4fa,
                5 => 0xcba6f7,
                6 => 0x94e2d5,
                7 => 0xcdd6f4,
                8..=15 => 0xa6adc8,
                _ => {
                    if is_fg {
                        return default_fg;
                    }
                    return default_bg;
                }
            };
            rgb(base).into()
        }
    }
}

impl Render for TerminalEntity {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let font_px = (13.0 * self.font_scale).clamp(8.0, 26.0);
        let line_h = (font_px * 1.35).ceil();
        let term_bg: Hsla = rgb(0x11111b).into();
        let term_fg: Hsla = rgb(0xcdd6f4).into();
        let cursor_bg: Hsla = rgb(0xf5e0dc).into();
        let cursor_fg: Hsla = rgb(0x11111b).into();
        let border_color = theme.border;
        let muted_fg = theme.muted_foreground;

        let mut rows_elements = Vec::with_capacity(self.rows);
        if let Ok(term) = self.term.lock() {
            let content = term.renderable_content();
            let cursor_point = content.cursor.point;
            let mut line_cells: Vec<Vec<(char, Hsla, Hsla, bool)>> =
                vec![Vec::with_capacity(self.cols); self.rows];

            for indexed in content.display_iter {
                let row_ix = indexed.point.line.0;
                if row_ix >= 0 && (row_ix as usize) < self.rows {
                    let is_cursor = indexed.point == cursor_point;
                    let fg = if is_cursor {
                        cursor_fg
                    } else {
                        ansi_color_to_hsla(indexed.cell.fg, term_fg, term_bg, true)
                    };
                    let bg = if is_cursor {
                        cursor_bg
                    } else {
                        ansi_color_to_hsla(indexed.cell.bg, term_fg, term_bg, false)
                    };
                    let bold = indexed.cell.flags.contains(CellFlags::BOLD);
                    line_cells[row_ix as usize].push((indexed.cell.c, fg, bg, bold));
                }
            }

            for cells in line_cells {
                let mut row_div = h_flex()
                    .h(px(line_h))
                    .font_family("monospace")
                    .text_size(px(font_px))
                    .whitespace_nowrap();

                let mut run_text = String::new();
                let mut run_fg = term_fg;
                let mut run_bg = term_bg;

                for (ch, fg, bg, _bold) in cells {
                    if fg == run_fg && bg == run_bg {
                        run_text.push(ch);
                    } else {
                        if !run_text.is_empty() {
                            let s = std::mem::take(&mut run_text);
                            row_div = row_div.child(
                                div()
                                    .text_color(run_fg)
                                    .bg(run_bg)
                                    .child(SharedString::from(s)),
                            );
                        }
                        run_fg = fg;
                        run_bg = bg;
                        run_text.push(ch);
                    }
                }
                if !run_text.is_empty() {
                    row_div = row_div.child(
                        div()
                            .text_color(run_fg)
                            .bg(run_bg)
                            .child(SharedString::from(run_text)),
                    );
                }

                rows_elements.push(row_div);
            }
        }

        v_flex()
            .flex_1()
            .size_full()
            .gap(px(8.0))
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(
                        h_flex()
                            .gap(px(8.0))
                            .items_center()
                            .child(if self.connected {
                                Tag::success().small().child(gettext("Connected"))
                            } else {
                                Tag::danger().small().child(gettext("Disconnected"))
                            })
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted_fg)
                                    .child(SharedString::from(format!(
                                        "{}x{}",
                                        self.cols, self.rows
                                    ))),
                            ),
                    )
                    .child(
                        h_flex()
                            .gap(px(6.0))
                            .items_center()
                            .child(
                                Button::new("term-copy")
                                    .outline()
                                    .xsmall()
                                    .label(gettext("Copy"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.copy_screen_text(cx);
                                    })),
                            )
                            .child(
                                Button::new("term-paste")
                                    .outline()
                                    .xsmall()
                                    .label(gettext("Paste"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.paste_from_clipboard(cx);
                                    })),
                            )
                            .child(
                                Button::new("term-zoom-out")
                                    .outline()
                                    .xsmall()
                                    .label("-")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.font_scale = (this.font_scale - 0.1).max(0.6);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted_fg)
                                    .child(SharedString::from(format!(
                                        "{:.0}%",
                                        self.font_scale * 100.0
                                    ))),
                            )
                            .child(
                                Button::new("term-zoom-in")
                                    .outline()
                                    .xsmall()
                                    .label("+")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.font_scale = (this.font_scale + 0.1).min(2.2);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("term-reconnect")
                                    .primary()
                                    .xsmall()
                                    .label(gettext("Reconnect"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.connect(cx);
                                    })),
                            ),
                    ),
            )
            .when_some(self.error.as_ref(), |el, err| {
                el.child(
                    div()
                        .text_xs()
                        .text_color(theme.danger)
                        .child(SharedString::from(err.clone())),
                )
            })
            .child({
                let this_entity = cx.entity();
                div()
                    .id("terminal-surface")
                    .track_focus(&self.focus_handle)
                    .on_key_down(cx.listener(Self::handle_key_down))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.focus_handle.focus(window, cx);
                    }))
                    .relative()
                    .flex_1()
                    .size_full()
                    .p(px(10.0))
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(border_color)
                    .bg(term_bg)
                    .overflow_hidden()
                    .child(
                        gpui::canvas(
                            move |bounds, _window, cx| {
                                let char_w = font_px * 0.60;
                                let cols = ((f32::from(bounds.size.width) - 20.0) / char_w)
                                    .floor()
                                    .max(20.0) as usize;
                                let rows = ((f32::from(bounds.size.height) - 20.0) / line_h)
                                    .floor()
                                    .max(6.0) as usize;
                                this_entity.update(cx, |this, _cx| {
                                    this.resize_if_needed(cols, rows);
                                });
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .inset_0(),
                    )
                    .child(v_flex().size_full().children(rows_elements))
            })
    }
}
