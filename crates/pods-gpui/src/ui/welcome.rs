use std::path::Path;

use gpui::App;
use gpui::AppContext;
use gpui::Context;
use gpui::Entity;
use gpui::IntoElement;
use gpui::ParentElement;
use gpui::SharedString;
use gpui::Styled;
use gpui::Window;
use gpui::div;
use gpui::prelude::*;
use gpui::px;
use gpui_component::ActiveTheme;
use gpui_component::Sizable;
use gpui_component::StyledExt;
use gpui_component::WindowExt;
use gpui_component::button::Button;
use gpui_component::button::ButtonVariants;
use gpui_component::h_flex;
use gpui_component::input::Input;
use gpui_component::input::InputState;
use gpui_component::v_flex;
use pods_core::i18n::gettext;

use crate::state::ConnectionManagerEntity;

pub struct DiscoveredSocket {
    pub label: String,
    pub url: String,
}

pub fn discover_local_sockets() -> Vec<DiscoveredSocket> {
    let mut found = Vec::new();

    if let Ok(runtime_dir) = std::env::var("XDG_RUNTIME_DIR") {
        let rootless_podman = format!("{runtime_dir}/podman/podman.sock");
        if Path::new(&rootless_podman).exists() {
            found.push(DiscoveredSocket {
                label: gettext("Local Podman (Rootless)"),
                url: format!("unix://{rootless_podman}"),
            });
        }
    }

    let root_podman = "/run/podman/podman.sock";
    if Path::new(root_podman).exists() {
        found.push(DiscoveredSocket {
            label: gettext("Local Podman (System)"),
            url: format!("unix://{root_podman}"),
        });
    }

    let docker_sock = "/var/run/docker.sock";
    if Path::new(docker_sock).exists() {
        found.push(DiscoveredSocket {
            label: gettext("Local Docker"),
            url: format!("unix://{docker_sock}"),
        });
    }

    found
}

pub fn open_new_connection_dialog(
    mgr: Entity<ConnectionManagerEntity>,
    window: &mut Window,
    cx: &mut App,
) {
    let default_url = discover_local_sockets()
        .into_iter()
        .next()
        .map(|s| s.url)
        .unwrap_or_else(|| "unix:///run/podman/podman.sock".to_owned());

    let name_input = cx.new(|cx| {
        InputState::new(window, cx).placeholder(gettext("Connection name (e.g. Local Podman)"))
    });
    let url_input = cx.new(|cx| {
        let mut state = InputState::new(window, cx).placeholder("unix:///run/podman/podman.sock");
        state.set_value(default_url, window, cx);
        state
    });

    window.open_dialog(cx, move |dialog, _window, _cx| {
        let name_input = name_input.clone();
        let url_input = url_input.clone();
        let mgr = mgr.clone();

        dialog
            .title(gettext("New Connection"))
            .child(
                v_flex()
                    .gap(px(12.0))
                    .child(
                        v_flex()
                            .gap(px(4.0))
                            .child(div().text_sm().font_semibold().child(gettext("Name")))
                            .child(Input::new(&name_input)),
                    )
                    .child(
                        v_flex()
                            .gap(px(4.0))
                            .child(div().text_sm().font_semibold().child(gettext("URL")))
                            .child(Input::new(&url_input)),
                    ),
            )
            .footer(
                h_flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(
                        Button::new("cancel-new-conn")
                            .label(gettext("Cancel"))
                            .on_click(|_, window, cx| {
                                window.close_dialog(cx);
                            }),
                    )
                    .child(
                        Button::new("submit-new-conn")
                            .primary()
                            .label(gettext("Connect"))
                            .on_click(move |_, window, cx| {
                                let name = name_input.read(cx).value().trim().to_owned();
                                let url = url_input.read(cx).value().trim().to_owned();
                                if name.is_empty() || url.is_empty() {
                                    return;
                                }
                                mgr.update(cx, |mgr, cx| {
                                    mgr.add_and_connect(name, url, None, cx);
                                });
                                window.close_dialog(cx);
                            }),
                    ),
            )
    });
}

pub fn open_edit_connection_dialog(
    mgr: Entity<ConnectionManagerEntity>,
    uuid: String,
    current_name: String,
    current_url: String,
    window: &mut Window,
    cx: &mut App,
) {
    let name_input = cx.new(|cx| {
        let mut input = InputState::new(window, cx).placeholder(gettext("Connection name"));
        input.set_value(current_name, window, cx);
        input
    });
    let url_input = cx.new(|cx| {
        let mut input = InputState::new(window, cx).placeholder("unix:///run/podman/podman.sock");
        input.set_value(current_url, window, cx);
        input
    });
    window.open_dialog(cx, move |dialog, _window, _cx| {
        let name_input = name_input.clone();
        let url_input = url_input.clone();
        let manager = mgr.clone();
        let uuid = uuid.clone();
        dialog
            .title(gettext("Edit Connection"))
            .child(
                v_flex()
                    .gap(px(12.0))
                    .child(
                        v_flex()
                            .gap(px(4.0))
                            .child(div().text_sm().font_semibold().child(gettext("Name")))
                            .child(Input::new(&name_input)),
                    )
                    .child(
                        v_flex()
                            .gap(px(4.0))
                            .child(div().text_sm().font_semibold().child(gettext("URL")))
                            .child(Input::new(&url_input)),
                    ),
            )
            .footer(
                h_flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(
                        Button::new("cancel-edit-connection")
                            .label(gettext("Cancel"))
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .child(
                        Button::new("submit-edit-connection")
                            .primary()
                            .label(gettext("Save"))
                            .on_click(move |_, window, cx| {
                                let name = name_input.read(cx).value().trim().to_owned();
                                let url = url_input.read(cx).value().trim().to_owned();
                                if name.is_empty() || url.is_empty() {
                                    return;
                                }
                                manager.update(cx, |manager, cx| {
                                    manager.update_connection(&uuid, name, url, cx)
                                });
                                window.close_dialog(cx);
                            }),
                    ),
            )
    });
}

pub fn render_welcome_page<V: 'static>(
    mgr: Entity<ConnectionManagerEntity>,
    cx: &mut Context<V>,
) -> impl IntoElement {
    let sockets = discover_local_sockets();
    let theme = cx.theme();

    v_flex()
        .flex_1()
        .items_center()
        .justify_center()
        .gap(px(16.0))
        .p(px(32.0))
        .child(
            v_flex()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .text_2xl()
                        .font_bold()
                        .child(SharedString::from(gettext("Welcome to Containerium"))),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.muted_foreground)
                        .child(SharedString::from(gettext(
                            "Connect to a Podman or Docker engine to manage containers, pods, images, and volumes.",
                        ))),
                ),
        )
        .when(!sockets.is_empty(), |this| {
            this.child(
                v_flex()
                    .gap(px(8.0))
                    .items_center()
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child(SharedString::from(gettext("Detected Local Sockets"))),
                    )
                    .child(h_flex().gap(px(8.0)).children(sockets.into_iter().enumerate().map(
                        |(idx, sock)| {
                            let mgr = mgr.clone();
                            let label = sock.label.clone();
                            let url = sock.url.clone();
                            Button::new(("quick-connect", idx))
                                .primary()
                                .small()
                                .label(label.clone())
                                .on_click(move |_, _, cx| {
                                    mgr.update(cx, |mgr, cx| {
                                        mgr.add_and_connect(label.clone(), url.clone(), None, cx);
                                    });
                                })
                        },
                    ))),
            )
        })
        .child(
            Button::new("open-new-conn-dialog")
                .outline()
                .label(gettext("Add Custom Connection..."))
                .on_click(move |_, window, cx| {
                    open_new_connection_dialog(mgr.clone(), window, cx);
                }),
        )
}
