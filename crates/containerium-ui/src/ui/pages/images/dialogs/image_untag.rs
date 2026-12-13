use super::*;

pub fn open_image_untag_dialog(
    client: Entity<ClientEntity>,
    id: String,
    window: &mut Window,
    cx: &mut App,
) {
    let repo_input = cx.new(|cx| InputState::new(window, cx).placeholder("repository/name"));
    let tag_input = cx.new(|cx| InputState::new(window, cx).placeholder("latest"));
    window.open_dialog(cx, move |dialog, _window, _cx| {
        let repo_input = repo_input.clone();
        let tag_input = tag_input.clone();
        let client = client.clone();
        let id = id.clone();
        dialog
            .title(gettext("Remove Image Tag"))
            .child(
                v_flex()
                    .gap(px(10.0))
                    .child(labeled_input(gettext("Repository"), &repo_input))
                    .child(labeled_input(gettext("Tag"), &tag_input)),
            )
            .footer(
                h_flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(
                        Button::new("cancel-untag-image")
                            .label(gettext("Cancel"))
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .child(
                        Button::new("submit-untag-image")
                            .danger()
                            .label(gettext("Remove Tag"))
                            .on_click(move |_, window, cx| {
                                let repo = repo_input.read(cx).value().trim().to_owned();
                                let tag = tag_input.read(cx).value().trim().to_owned();
                                if repo.is_empty() || tag.is_empty() {
                                    return;
                                }
                                client.update(cx, |client, cx| {
                                    client.untag_image(id.clone(), repo, tag, cx)
                                });
                                window.close_dialog(cx);
                            }),
                    ),
            )
    });
}
