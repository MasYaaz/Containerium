use containerium_core::i18n::gettext;
use containerium_core::rt::Promise;
use containerium_engine::Engine;
use containerium_engine::dto;
use std::path::PathBuf;

use gpui::AnyElement;
use gpui::App;
use gpui::Context;
use gpui::Entity;
use gpui::IntoElement;
use gpui::ParentElement;
use gpui::Render;
use gpui::SharedString;
use gpui::StatefulInteractiveElement;
use gpui::Styled;
use gpui::Window;
use gpui::div;
use gpui::prelude::*;
use gpui::px;
use gpui_component::ActiveTheme;
use gpui_component::Disableable;
use gpui_component::Icon;
use gpui_component::IconName;
use gpui_component::Sizable;
use gpui_component::StyledExt;
use gpui_component::WindowExt;
use gpui_component::button::Button;
use gpui_component::button::ButtonVariants;
use gpui_component::h_flex;
use gpui_component::scroll::ScrollableElement;
use gpui_component::spinner::Spinner;
use gpui_component::v_flex;
use gpui_kit_assets::IconName as AssetIconName;

#[cfg(target_os = "linux")]
use ashpd::desktop::file_chooser::OpenFileRequest;

use crate::state::ClientEntity;
use crate::ui::components::confirm_dialog::open_confirm_dialog;
use crate::ui::pages::format_bytes;

pub struct VolumeBrowserEntity {
    client: Entity<ClientEntity>,
    engine: Engine,
    container_id: String,
    root: String,
    current: String,
    entries: Vec<dto::VolumeEntry>,
    loading: bool,
    running: bool,
    error: Option<String>,
    _task: Option<gpui::Task<()>>,
}

impl VolumeBrowserEntity {
    pub fn new(
        client: Entity<ClientEntity>,
        engine: Engine,
        container_id: String,
        root: String,
        running: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut entity = Self {
            client,
            engine,
            container_id,
            current: root.clone(),
            root,
            entries: Vec::new(),
            loading: running,
            running,
            error: (!running).then(|| gettext("Start the container to browse volume contents")),
            _task: None,
        };
        if running {
            entity.load(cx);
        }
        entity
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        self.loading = true;
        self.error = None;
        let engine = self.engine.clone();
        let container_id = self.container_id.clone();
        let path = self.current.clone();

        let task = cx.spawn(async move |this, cx| {
            let result = Promise::new(async move {
                engine
                    .containers()
                    .get(container_id)
                    .list_directory(&path)
                    .await
            })
            .exec()
            .await;

            let _ = this.update(cx, |this, cx| {
                this.loading = false;
                match result {
                    Ok(mut entries) => {
                        entries.sort_by(|left, right| {
                            right
                                .is_dir
                                .cmp(&left.is_dir)
                                .then_with(|| {
                                    left.name.to_lowercase().cmp(&right.name.to_lowercase())
                                })
                                .then_with(|| left.name.cmp(&right.name))
                        });
                        this.entries = entries;
                        this.error = None;
                    }
                    Err(err) => {
                        this.entries.clear();
                        this.error = Some(err.to_string());
                    }
                }
                cx.notify();
            });
        });
        self._task = Some(task);
    }

    fn navigate_to(&mut self, path: String, cx: &mut Context<Self>) {
        if path == self.current && !self.loading {
            return;
        }
        self.current = path;
        self.entries.clear();
        self.load(cx);
    }

    fn go_up(&mut self, cx: &mut Context<Self>) {
        if self.current == self.root {
            return;
        }
        let parent = parent_path(&self.current, &self.root);
        self.navigate_to(parent, cx);
    }

    fn join_path(base: &str, name: &str) -> String {
        if base.ends_with('/') {
            format!("{base}{name}")
        } else {
            format!("{base}/{name}")
        }
    }

    fn upload(&mut self, local_path: String, cx: &mut Context<Self>) {
        let container_dir = self.current.clone();
        let engine = self.engine.clone();
        let container_id = self.container_id.clone();
        let task = cx.spawn(async move |this, cx| {
            let result = Promise::new(async move {
                let name = local_path.rsplit('/').next().unwrap_or("file").to_owned();
                let contents = tokio::fs::read(&local_path).await?;
                engine
                    .containers()
                    .get(container_id)
                    .copy_file_to(container_dir, name, contents)
                    .await
            })
            .exec()
            .await;

            let _ = this.update(cx, |this, cx| match result {
                Ok(()) => {
                    this.error = None;
                    this.load(cx);
                }
                Err(err) => {
                    this.error = Some(err.to_string());
                    cx.notify();
                }
            });
        });
        self._task = Some(task);
    }

    fn upload_folder(
        &mut self,
        local_path: String,
        selected_dir: Option<PathBuf>,
        cx: &mut Context<Self>,
    ) {
        let container_dir = self.current.clone();
        let engine = self.engine.clone();
        let container_id = self.container_id.clone();
        let task = cx.spawn(async move |this, cx| {
            let result = Promise::new(async move {
                let trimmed = local_path.trim_end_matches(['/', '\\']);
                let folder_name = trimmed
                    .rsplit(['/', '\\'])
                    .next()
                    .unwrap_or("folder")
                    .to_owned();
                let container = engine.containers().get(container_id);
                if let Some(dir) = selected_dir {
                    container.copy_dir_to(container_dir, folder_name, dir).await
                } else if local_path.to_lowercase().ends_with(".zip") {
                    let name = folder_name
                        .strip_suffix(".zip")
                        .unwrap_or(&folder_name)
                        .to_owned();
                    let zip = tokio::fs::read(&local_path).await?;
                    container.copy_zip_to(container_dir, name, zip).await
                } else {
                    container
                        .copy_dir_to(
                            container_dir,
                            folder_name,
                            std::path::PathBuf::from(&local_path),
                        )
                        .await
                }
            })
            .exec()
            .await;

            let _ = this.update(cx, |this, cx| match result {
                Ok(()) => {
                    this.error = None;
                    this.load(cx);
                }
                Err(err) => {
                    this.error = Some(err.to_string());
                    cx.notify();
                }
            });
        });
        self._task = Some(task);
    }

    fn delete_entry(&mut self, container_path: String, cx: &mut Context<Self>) {
        let engine = self.engine.clone();
        let container_id = self.container_id.clone();
        let task = cx.spawn(async move |this, cx| {
            let result = Promise::new(async move {
                engine
                    .containers()
                    .get(container_id)
                    .delete_path(&container_path)
                    .await
            })
            .exec()
            .await;

            let _ = this.update(cx, |this, cx| match result {
                Ok(()) => {
                    this.error = None;
                    this.load(cx);
                }
                Err(err) => {
                    this.error = Some(err.to_string());
                    cx.notify();
                }
            });
        });
        self._task = Some(task);
    }

    fn download(
        &mut self,
        container_path: String,
        local_path: String,
        is_dir: bool,
        cx: &mut Context<Self>,
    ) {
        let client = self.client.clone();
        let container_id = self.container_id.clone();
        client.update(cx, |client, cx| {
            client.download_file_from_container(
                container_id,
                container_path,
                local_path,
                is_dir,
                cx,
            );
        });
    }

    fn start_download(
        &mut self,
        container_path: String,
        file_name: String,
        is_dir: bool,
        cx: &mut Context<Self>,
    ) {
        let directory = initial_download_dir();
        let suggested = if is_dir {
            format!("{file_name}.zip")
        } else {
            file_name
        };
        let receiver = cx.prompt_for_new_path(&directory, Some(&suggested));
        let task = cx.spawn(async move |this, cx| {
            let result = Promise::new(async move { receiver.await }).exec().await;
            let Ok(Ok(Some(path))) = result else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.download(
                    container_path,
                    path.to_string_lossy().into_owned(),
                    is_dir,
                    cx,
                );
            });
        });
        self._task = Some(task);
    }
}

fn parent_path(current: &str, root: &str) -> String {
    let trimmed = current.trim_end_matches('/');
    let root_trimmed = root.trim_end_matches('/');
    if trimmed == root_trimmed {
        return root.to_owned();
    }
    match trimmed.rfind('/') {
        Some(ix) if ix > 0 => {
            let parent = &trimmed[..ix];
            if parent.starts_with(root_trimmed) {
                parent.to_owned()
            } else {
                root.to_owned()
            }
        }
        Some(_) => "/".to_owned(),
        None => root.to_owned(),
    }
}

fn initial_download_dir() -> std::path::PathBuf {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| std::path::PathBuf::from("/"))
}

impl Render for VolumeBrowserEntity {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let border_color = theme.border;
        let muted_fg = theme.muted_foreground;
        let secondary_bg = theme.secondary;

        let up_disabled = self.current == self.root;

        let entry_rows: Vec<AnyElement> = self
            .entries
            .iter()
            .enumerate()
            .map(|(ix, entry)| {
                let is_dir = entry.is_dir;
                let name = entry.name.clone();
                let current = self.current.clone();
                let download_path = VolumeBrowserEntity::join_path(&current, &name);
                let download_name = name.clone();
                let delete_path = VolumeBrowserEntity::join_path(&current, &name);
                let delete_name = name.clone();
                h_flex()
                    .id(("volume-entry", ix))
                    .w_full()
                    .items_center()
                    .gap(px(8.0))
                    .px(px(10.0))
                    .py(px(7.0))
                    .text_xs()
                    .border_t_1()
                    .border_color(border_color)
                    .when(ix == 0, |row| row.border_t_0())
                    .when(is_dir, |row| {
                        row.cursor_pointer()
                            .hover(|style| style.bg(theme.list_hover))
                    })
                    .child(
                        Icon::new(if is_dir {
                            IconName::Folder
                        } else {
                            IconName::File
                        })
                        .size_3()
                        .text_color(muted_fg),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(SharedString::from(name.clone())),
                    )
                    .child(
                        div()
                            .flex_none()
                            .text_color(muted_fg)
                            .child(SharedString::from(if is_dir {
                                String::new()
                            } else {
                                format_bytes(entry.size)
                            })),
                    )
                    .child(
                        Button::new(("volume-download", ix))
                            .ghost()
                            .xsmall()
                            .icon(AssetIconName::Download)
                            .tooltip(gettext("Download"))
                            .accessibility_label(gettext("Download"))
                            .on_click(cx.listener(move |this, _, _window, cx| {
                                cx.stop_propagation();
                                this.start_download(
                                    download_path.clone(),
                                    download_name.clone(),
                                    is_dir,
                                    cx,
                                );
                            })),
                    )
                    .child(
                        Button::new(("volume-delete", ix))
                            .ghost()
                            .xsmall()
                            .icon(AssetIconName::Trash)
                            .tooltip(gettext("Delete"))
                            .accessibility_label(gettext("Delete"))
                            .on_click(cx.listener(move |_this, _, window, cx| {
                                cx.stop_propagation();
                                let browser = cx.entity();
                                let delete_path = delete_path.clone();
                                let delete_name = delete_name.clone();
                                open_confirm_dialog(
                                    gettext("Delete"),
                                    format!("{} {delete_name}?", gettext("Delete")),
                                    gettext("Delete"),
                                    move |cx| {
                                        let delete_path = delete_path.clone();
                                        let browser = browser.clone();
                                        let _ = browser.update(
                                            cx,
                                            |this: &mut VolumeBrowserEntity, cx| {
                                                this.delete_entry(delete_path, cx);
                                            },
                                        );
                                    },
                                    window,
                                    cx,
                                );
                            })),
                    )
                    .when(is_dir, |row| {
                        row.on_click(cx.listener(move |this, _, _, cx| {
                            let next = VolumeBrowserEntity::join_path(&current, &name);
                            this.navigate_to(next, cx);
                        }))
                    })
                    .into_any_element()
            })
            .collect();

        let list_body: AnyElement = if self.loading {
            h_flex()
                .gap(px(8.0))
                .p(px(12.0))
                .text_xs()
                .text_color(muted_fg)
                .child(Spinner::new())
                .child(SharedString::from(gettext("Loading...")))
                .into_any_element()
        } else if let Some(err) = self.error.as_ref() {
            div()
                .p(px(12.0))
                .text_xs()
                .text_color(theme.danger)
                .child(SharedString::from(err.clone()))
                .into_any_element()
        } else if entry_rows.is_empty() {
            div()
                .p(px(12.0))
                .text_xs()
                .text_color(muted_fg)
                .child(SharedString::from(gettext("This folder is empty")))
                .into_any_element()
        } else {
            v_flex().w_full().children(entry_rows).into_any_element()
        };

        let upload_button = Button::new("volume-browser-upload")
            .outline()
            .xsmall()
            .icon(AssetIconName::Upload)
            .label(gettext("Upload"))
            .disabled(!self.running)
            .on_click(cx.listener(|_this, _, window, cx| {
                #[cfg(target_os = "linux")]
                {
                    let browser = cx.weak_entity();
                    window
                        .spawn(cx, async move |cx| {
                            let req = OpenFileRequest::default().title("Select File to Upload");
                            if let Ok(resp) = req.send().await
                                && let Ok(files) = resp.response()
                                && let Some(uri) = files.uris().first()
                                && let Some(path) = file_uri_to_path(uri.as_str())
                            {
                                let _ = cx.update(|_window, cx| {
                                    let _ =
                                        browser.update(cx, |this: &mut VolumeBrowserEntity, cx| {
                                            this.upload(path.clone(), cx);
                                        });
                                });
                            }
                        })
                        .detach();
                }
                #[cfg(not(target_os = "linux"))]
                {
                    let _ = (window, cx);
                }
            }));

        let upload_folder_button = Button::new("volume-browser-upload-folder")
            .outline()
            .xsmall()
            .icon(AssetIconName::FolderUp)
            .label(gettext("Upload Folder"))
            .disabled(!self.running)
            .on_click(cx.listener(|_this, _, window, cx| {
                #[cfg(target_os = "linux")]
                {
                    let browser = cx.weak_entity();
                    window
                        .spawn(cx, async move |cx| {
                            let req = OpenFileRequest::default()
                                .title("Select Folder to Upload")
                                .directory(true);
                            if let Ok(resp) = req.send().await
                                && let Ok(files) = resp.response()
                                && let Some(uri) = files.uris().first()
                            {
                                let path = file_uri_to_path(uri.as_str())
                                    .map(|raw| raw.trim_end_matches('/').to_owned())
                                    .unwrap_or_default();
                                let selected_dir = if path.is_empty() {
                                    None
                                } else {
                                    let candidate = PathBuf::from(&path);
                                    candidate.is_dir().then_some(candidate)
                                };
                                if path.is_empty() && selected_dir.is_none() {
                                    return;
                                }
                                let _ = cx.update(|_window, cx| {
                                    let _ =
                                        browser.update(cx, |this: &mut VolumeBrowserEntity, cx| {
                                            this.upload_folder(path.clone(), selected_dir, cx);
                                        });
                                });
                            }
                        })
                        .detach();
                }
                #[cfg(not(target_os = "linux"))]
                {
                    let _ = (window, cx);
                }
            }));

        v_flex()
            .w_full()
            .gap(px(8.0))
            .child(
                h_flex()
                    .w_full()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        Button::new("volume-browser-up")
                            .outline()
                            .xsmall()
                            .icon(IconName::ArrowUp)
                            .label(gettext("Up"))
                            .disabled(up_disabled)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.go_up(cx);
                            })),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .text_ellipsis()
                            .font_family("monospace")
                            .text_xs()
                            .text_color(muted_fg)
                            .child(SharedString::from(self.current.clone())),
                    )
                    .child(upload_button)
                    .child(upload_folder_button)
                    .child(
                        Button::new("volume-browser-refresh")
                            .outline()
                            .xsmall()
                            .icon(IconName::RefreshCw)
                            .label(gettext("Refresh"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.load(cx);
                            })),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .h(px(340.0))
                    .overflow_y_scrollbar()
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(border_color)
                    .bg(secondary_bg)
                    .child(list_body),
            )
    }
}

#[cfg(target_os = "linux")]
fn file_uri_to_path(uri: &str) -> Option<String> {
    let path = uri.strip_prefix("file://")?;
    let mut decoded = Vec::with_capacity(path.len());
    let mut bytes = path.bytes();
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            let high = (bytes.next()? as char).to_digit(16)? as u8;
            let low = (bytes.next()? as char).to_digit(16)? as u8;
            decoded.push((high << 4) | low);
        } else {
            decoded.push(byte);
        }
    }
    Some(String::from_utf8_lossy(&decoded).into_owned())
}

pub fn open_volume_browser_dialog(
    client: Entity<ClientEntity>,
    container_id: String,
    volume_name: String,
    root_path: String,
    running: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let engine = client.read(cx).engine().clone();
    let browser = cx.new(|cx| {
        VolumeBrowserEntity::new(
            client.clone(),
            engine,
            container_id.clone(),
            root_path.clone(),
            running,
            cx,
        )
    });

    window.open_dialog(cx, move |dialog, _window, _cx| {
        dialog
            .width(px(540.0))
            .title(SharedString::from(format!(
                "{}: {}",
                gettext("Volume Contents"),
                volume_name
            )))
            .child(browser.clone())
            .footer(
                h_flex().justify_end().child(
                    Button::new("close-volume-browser")
                        .label(gettext("Close"))
                        .on_click(|_, window, cx| window.close_dialog(cx)),
                ),
            )
    });
}
