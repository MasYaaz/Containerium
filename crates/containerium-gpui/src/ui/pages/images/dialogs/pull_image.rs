use super::*;

pub fn open_pull_image_dialog(client: Entity<ClientEntity>, window: &mut Window, cx: &mut App) {
    let ref_input =
        cx.new(|cx| InputState::new(window, cx).placeholder("docker.io/library/alpine:latest"));

    window.open_dialog(cx, move |dialog, _window, cx| {
        let ref_input = ref_input.clone();
        let client = client.clone();

        dialog
            .title(gettext("Pull Image"))
            .child(
                div()
                    .mb(px(8.0))
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(gettext("Use a full registry reference, such as docker.io/library/alpine:latest or ghcr.io/owner/image:tag.")),
            )
            .child(labeled_input(gettext("Image Reference"), &ref_input))
            .footer(
                h_flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(
                        Button::new("cancel-pull-image")
                            .label(gettext("Cancel"))
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .child(
                        Button::new("submit-pull-image")
                            .primary()
                            .label(gettext("Pull"))
                            .on_click(move |_, window, cx| {
                                let reference = ref_input.read(cx).value().trim().to_owned();
                                if reference.is_empty() {
                                    return;
                                }
                                client.update(cx, |c, cx| {
                                    c.pull_image(opts::ImagePullOpts { reference }, cx);
                                });
                                window.close_dialog(cx);
                            }),
                    ),
            )
    });
}
