use std::path::Path;

use containerium_core::i18n::gettext;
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

use crate::state::ConnectionManagerEntity;

mod connection_form;
pub use connection_form::{
    discover_local_sockets, open_edit_connection_dialog, open_new_connection_dialog,
};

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
