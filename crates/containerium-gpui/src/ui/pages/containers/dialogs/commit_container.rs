use super::*;

pub fn open_commit_container_dialog(
    client: Entity<ClientEntity>,
    id: String,
    window: &mut Window,
    cx: &mut App,
) {
    let repo_input = cx.new(|cx| InputState::new(window, cx).placeholder("repository/name"));
    let tag_input = cx.new(|cx| InputState::new(window, cx).placeholder("latest"));
    let author_input =
        cx.new(|cx| InputState::new(window, cx).placeholder(gettext("Optional author")));
    let comment_input =
        cx.new(|cx| InputState::new(window, cx).placeholder(gettext("Optional comment")));
    window.open_dialog(cx, move |dialog, _window, _cx| {
        let repo_input = repo_input.clone();
        let tag_input = tag_input.clone();
        let author_input = author_input.clone();
        let comment_input = comment_input.clone();
        let client = client.clone();
        let id = id.clone();
        dialog
            .title(gettext("Commit Container"))
            .child(
                v_flex()
                    .gap(px(10.0))
                    .child(labeled_input(gettext("Repository"), &repo_input))
                    .child(labeled_input(gettext("Tag"), &tag_input))
                    .child(labeled_input(gettext("Author"), &author_input))
                    .child(labeled_input(gettext("Comment"), &comment_input)),
            )
            .footer(
                h_flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(
                        Button::new("cancel-commit-container")
                            .label(gettext("Cancel"))
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .child(
                        Button::new("submit-commit-container")
                            .primary()
                            .label(gettext("Commit"))
                            .on_click(move |_, window, cx| {
                                let repo = repo_input.read(cx).value().trim().to_owned();
                                if repo.is_empty() {
                                    return;
                                }
                                let tag = tag_input.read(cx).value().trim().to_owned();
                                let author = author_input.read(cx).value().trim().to_owned();
                                let comment = comment_input.read(cx).value().trim().to_owned();
                                client.update(cx, |client, cx| {
                                    client.commit_container(
                                        id.clone(),
                                        opts::ContainerCommitOpts {
                                            repo: Some(repo),
                                            tag: (!tag.is_empty()).then_some(tag),
                                            author: (!author.is_empty()).then_some(author),
                                            comment: (!comment.is_empty()).then_some(comment),
                                            ..Default::default()
                                        },
                                        cx,
                                    )
                                });
                                window.close_dialog(cx);
                            }),
                    ),
            )
    });
}
