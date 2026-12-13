use futures::StreamExt;
use gpui::AppContext;
use gpui::Context;
use gpui::Entity;
use gpui::IntoElement;
use gpui::ParentElement;
use gpui::Render;
use gpui::SharedString;
use gpui::Styled;
use gpui::Subscription;
use gpui::Task;
use gpui::Window;
use gpui::div;
use gpui::prelude::*;
use gpui::px;
use gpui_component::ActiveTheme;
use gpui_component::Sizable;
use gpui_component::button::Button;
use gpui_component::button::ButtonVariants;
use gpui_component::h_flex;
use gpui_component::input::Input;
use gpui_component::input::InputState;
use gpui_component::v_flex;
use gpui_component::v_virtual_list;
use containerium_core::i18n::gettext;
use containerium_core::rt::Pipe;
use containerium_engine::Engine;
use containerium_engine::opts::LogsOpts;

pub struct LogViewerEntity {
    engine: Engine,
    container_id: String,
    lines: Vec<String>,
    search_input: Entity<InputState>,
    show_timestamps: bool,
    font_scale: f32,
    error: Option<String>,
    _stream_task: Option<Task<()>>,
    _sub: Subscription,
}

impl LogViewerEntity {
    pub fn new(
        engine: Engine,
        container_id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(gettext("Filter logs...")));
        let sub = cx.observe(&search_input, |_, _, cx| cx.notify());

        let mut entity = Self {
            engine,
            container_id,
            lines: Vec::new(),
            search_input,
            show_timestamps: false,
            font_scale: 1.0,
            error: None,
            _stream_task: None,
            _sub: sub,
        };
        entity.restart_stream(cx);
        entity
    }

    fn restart_stream(&mut self, cx: &mut Context<Self>) {
        self.lines.clear();
        self.error = None;
        let engine = self.engine.clone();
        let cid = self.container_id.clone();
        let timestamps = self.show_timestamps;

        let task = cx.spawn(async move |this, cx| {
            let mut stream = Pipe::new(engine.containers(), move |containers| {
                let api = containers.get(cid);
                let opts = LogsOpts {
                    follow: true,
                    stdout: true,
                    stderr: true,
                    timestamps,
                    tail: "500".to_owned(),
                    ..Default::default()
                };
                Box::pin(async_stream::stream! {
                    let mut inner = api.logs(opts);
                    while let Some(item) = inner.next().await {
                        yield item;
                    }
                })
            })
            .stream();

            while let Some(item) = stream.next().await {
                let cont = match item {
                    Ok(chunk) => {
                        let bytes: bytes::Bytes = chunk.into();
                        let text = String::from_utf8_lossy(&bytes).into_owned();
                        this.update(cx, |this, cx| {
                            for line in text.lines() {
                                this.lines.push(line.to_owned());
                            }
                            if this.lines.len() > 5000 {
                                let excess = this.lines.len() - 5000;
                                this.lines.drain(..excess);
                            }
                            cx.notify();
                        })
                        .is_ok()
                    }
                    Err(err) => {
                        let _ = this.update(cx, |this, cx| {
                            this.error = Some(err.to_string());
                            cx.notify();
                        });
                        false
                    }
                };
                if !cont {
                    break;
                }
            }
        });

        self._stream_task = Some(task);
        cx.notify();
    }
}

impl Render for LogViewerEntity {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.search_input.read(cx).value().to_lowercase();
        let filtered: Vec<String> = if query.is_empty() {
            self.lines.clone()
        } else {
            self.lines
                .iter()
                .filter(|l| l.to_lowercase().contains(&query))
                .cloned()
                .collect()
        };

        let count = filtered.len();
        let font_px = (13.0 * self.font_scale).clamp(8.0, 28.0);
        let row_h = (font_px * 1.55).ceil();
        let theme = cx.theme();
        let border_color = theme.border;
        let muted_fg = theme.muted_foreground;
        let bg = theme.secondary;

        let this_entity = cx.entity();

        v_flex()
            .flex_1()
            .size_full()
            .gap(px(8.0))
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .w(px(260.0))
                            .child(Input::new(&self.search_input).small()),
                    )
                    .child(
                        h_flex()
                            .gap(px(6.0))
                            .items_center()
                            .child(
                                Button::new("logs-timestamps")
                                    .xsmall()
                                    .when(self.show_timestamps, |b| b.primary())
                                    .when(!self.show_timestamps, |b| b.outline())
                                    .label(gettext("Timestamps"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.show_timestamps = !this.show_timestamps;
                                        this.restart_stream(cx);
                                    })),
                            )
                            .child(
                                Button::new("logs-zoom-out")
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
                                Button::new("logs-zoom-in")
                                    .outline()
                                    .xsmall()
                                    .label("+")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.font_scale = (this.font_scale + 0.1).min(2.2);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("logs-reconnect")
                                    .ghost()
                                    .xsmall()
                                    .label(gettext("Reload"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.restart_stream(cx);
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
            .child(
                div()
                    .flex_1()
                    .size_full()
                    .p(px(8.0))
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(border_color)
                    .bg(bg)
                    .child(if count == 0 {
                        div()
                            .flex()
                            .size_full()
                            .items_center()
                            .justify_center()
                            .text_xs()
                            .text_color(muted_fg)
                            .child(SharedString::from(gettext("No log lines yet")))
                            .into_any_element()
                    } else {
                        let item_sizes = vec![gpui::size(px(0.0), px(row_h)); count];
                        v_virtual_list(
                            this_entity,
                            "logs-vlist",
                            item_sizes.into(),
                            move |_this, visible_range, _window, _cx| {
                                visible_range
                                    .map(|ix| {
                                        let line = filtered[ix].clone();
                                        div()
                                            .h(px(row_h))
                                            .font_family("monospace")
                                            .text_size(px(font_px))
                                            .whitespace_nowrap()
                                            .child(SharedString::from(line))
                                    })
                                    .collect()
                            },
                        )
                        .size_full()
                        .into_any_element()
                    }),
            )
    }
}
