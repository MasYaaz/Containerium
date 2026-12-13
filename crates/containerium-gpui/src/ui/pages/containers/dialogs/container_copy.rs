use super::*;

pub fn open_container_copy_dialog(
    client: Entity<ClientEntity>,
    id: String,
    upload: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let container_path =
        cx.new(|cx| InputState::new(window, cx).placeholder(gettext("Container path")));
    let host_path =
        cx.new(|cx| InputState::new(window, cx).placeholder(gettext("Local archive path")));
    window.open_dialog(cx, move |dialog, _window, _cx| {
        let container_path = container_path.clone();
        let host_path = host_path.clone();
        let client = client.clone();
        let id = id.clone();
        let title = if upload {
            gettext("Copy File to Container")
        } else {
            gettext("Copy File from Container")
        };
        dialog
            .title(title)
            .child(
                v_flex()
                    .gap(px(10.0))
                    .child(labeled_input(gettext("Container path"), &container_path))
                    .child(labeled_input(
                        gettext("Local archive path (.tar)"),
                        &host_path,
                    )),
            )
            .footer(
                h_flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(
                        Button::new("cancel-container-copy")
                            .label(gettext("Cancel"))
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .child(
                        Button::new("submit-container-copy")
                            .primary()
                            .label(gettext("Copy"))
                            .on_click(move |_, window, cx| {
                                let remote = container_path.read(cx).value().trim().to_owned();
                                let local = host_path.read(cx).value().trim().to_owned();
                                if remote.is_empty() || local.is_empty() {
                                    return;
                                }
                                client.update(cx, |client, cx| {
                                    if upload {
                                        client.copy_to_container(id.clone(), local, remote, cx);
                                    } else {
                                        client.copy_from_container(id.clone(), remote, local, cx);
                                    }
                                });
                                window.close_dialog(cx);
                            }),
                    ),
            )
    });
}
