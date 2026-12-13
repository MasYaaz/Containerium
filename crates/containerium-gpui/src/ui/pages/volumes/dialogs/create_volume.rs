use super::*;

pub fn open_create_volume_dialog(client: Entity<ClientEntity>, window: &mut Window, cx: &mut App) {
    let name_input =
        cx.new(|cx| InputState::new(window, cx).placeholder(gettext("Optional volume name")));

    window.open_dialog(cx, move |dialog, _window, _cx| {
        let name_input = name_input.clone();
        let client = client.clone();

        dialog
            .title(gettext("Create Volume"))
            .child(labeled_input(gettext("Name"), &name_input))
            .footer(
                h_flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(
                        Button::new("cancel-create-vol")
                            .label(gettext("Cancel"))
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .child(
                        Button::new("submit-create-vol")
                            .primary()
                            .label(gettext("Create"))
                            .on_click(move |_, window, cx| {
                                let name = name_input.read(cx).value().trim().to_owned();
                                let vol_opts = opts::VolumeCreateOpts {
                                    name: (!name.is_empty()).then_some(name),
                                };
                                client.update(cx, |c, cx| {
                                    c.create_volume(vol_opts, cx);
                                });
                                window.close_dialog(cx);
                            }),
                    ),
            )
    });
}
