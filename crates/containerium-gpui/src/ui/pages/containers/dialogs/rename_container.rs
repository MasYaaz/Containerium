use super::*;

pub fn open_rename_container_dialog(
    client: Entity<ClientEntity>,
    id: String,
    current_name: String,
    window: &mut Window,
    cx: &mut App,
) {
    let name_input = cx.new(|cx| {
        let mut input = InputState::new(window, cx).placeholder(gettext("Container name"));
        input.set_value(current_name, window, cx);
        input
    });
    window.open_dialog(cx, move |dialog, _window, _cx| {
        let name_input = name_input.clone();
        let client = client.clone();
        let id = id.clone();
        dialog
            .title(gettext("Rename Container"))
            .child(labeled_input(gettext("Name"), &name_input))
            .footer(
                h_flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(
                        Button::new("cancel-rename-container")
                            .label(gettext("Cancel"))
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .child(
                        Button::new("submit-rename-container")
                            .primary()
                            .label(gettext("Rename"))
                            .on_click(move |_, window, cx| {
                                let name = name_input.read(cx).value().trim().to_owned();
                                if name.is_empty() {
                                    return;
                                }
                                client.update(cx, |client, cx| {
                                    client.rename_container(id.clone(), name, cx)
                                });
                                window.close_dialog(cx);
                            }),
                    ),
            )
    });
}
