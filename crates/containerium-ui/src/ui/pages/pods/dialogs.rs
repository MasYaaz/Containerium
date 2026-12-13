use gpui::{App, AppContext, Entity, ParentElement, Styled, Window, px};
use gpui_component::WindowExt;
use gpui_component::button::{Button, ButtonVariants};
use gpui_component::h_flex;
use gpui_component::input::InputState;
use gpui_component::v_flex;
use containerium_core::i18n::gettext;
use containerium_engine::opts;

use crate::state::ClientEntity;
use crate::ui::components::form_field::labeled_input;

pub fn open_create_pod_dialog(client: Entity<ClientEntity>, window: &mut Window, cx: &mut App) {
    let name_input = cx.new(|cx| InputState::new(window, cx).placeholder(gettext("Pod name")));
    let host_input =
        cx.new(|cx| InputState::new(window, cx).placeholder(gettext("Optional hostname")));

    window.open_dialog(cx, move |dialog, _window, _cx| {
        let name_input = name_input.clone();
        let host_input = host_input.clone();
        let client = client.clone();

        dialog
            .title(gettext("Create Pod"))
            .child(
                v_flex()
                    .gap(px(10.0))
                    .child(labeled_input(gettext("Name"), &name_input))
                    .child(labeled_input(gettext("Hostname"), &host_input)),
            )
            .footer(
                h_flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(
                        Button::new("cancel-create-pod")
                            .label(gettext("Cancel"))
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .child(
                        Button::new("submit-create-pod")
                            .primary()
                            .label(gettext("Create"))
                            .on_click(move |_, window, cx| {
                                let mut pod_opts = opts::PodCreateOpts::default();
                                let name = name_input.read(cx).value().trim().to_owned();
                                if !name.is_empty() {
                                    pod_opts.name = name;
                                }
                                let hostname = host_input.read(cx).value().trim().to_owned();
                                if !hostname.is_empty() {
                                    pod_opts.hostname = hostname;
                                }
                                client.update(cx, |c, cx| {
                                    c.create_pod(pod_opts, cx);
                                });
                                window.close_dialog(cx);
                            }),
                    ),
            )
    });
}
