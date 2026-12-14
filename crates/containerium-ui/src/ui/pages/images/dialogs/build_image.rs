use super::*;
use gpui::{IntoElement, prelude::FluentBuilder};

#[cfg(target_os = "linux")]
use ashpd::desktop::file_chooser::OpenFileRequest;

pub fn open_build_image_dialog(client: Entity<ClientEntity>, window: &mut Window, cx: &mut App) {
    let tag_input = cx.new(|cx| InputState::new(window, cx).placeholder("my-image:latest"));
    let path_input = cx.new(|cx| InputState::new(window, cx).placeholder("/path/to/context"));
    let dockerfile_input = cx.new(|cx| {
        let mut st = InputState::new(window, cx).placeholder("Dockerfile");
        st.set_value("Dockerfile".to_owned(), window, cx);
        st
    });

    window.open_dialog(cx, move |dialog, _window, _cx| {
        let tag_input = tag_input.clone();
        let path_input = path_input.clone();
        let dockerfile_input = dockerfile_input.clone();
        let client = client.clone();
        #[cfg(target_os = "linux")]
        let browse_path_input = path_input.clone();

        #[cfg(target_os = "linux")]
        let browse_button = Some(
            Button::new("browse-build-dir")
                .outline()
                .small()
                .label(gettext("Browse..."))
                .on_click(move |_, window, cx| {
                    let path_input = browse_path_input.clone();
                    window
                        .spawn(cx, async move |cx| {
                            let req = OpenFileRequest::default()
                                .title("Select Build Context Directory")
                                .directory(true);
                            if let Ok(resp) = req.send().await
                                && let Ok(files) = resp.response()
                                && let Some(uri) = files.uris().first()
                                && let Some(path) = file_uri_to_path(uri.as_str())
                            {
                                let _ = cx.update(|window, cx| {
                                    path_input.update(cx, |st, cx| {
                                        st.set_value(path.clone(), window, cx);
                                    });
                                });
                            }
                        })
                        .detach();
                })
                .into_any_element(),
        );

        #[cfg(not(target_os = "linux"))]
        let browse_button: Option<gpui::AnyElement> = None;

        dialog
            .title(gettext("Build Image"))
            .child(
                v_flex()
                    .gap(px(10.0))
                    .child(labeled_input(gettext("Tag"), &tag_input))
                    .child(
                        v_flex()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .text_sm()
                                    .font_semibold()
                                    .child(gettext("Context Directory")),
                            )
                            .child(
                                h_flex()
                                    .gap(px(8.0))
                                    .child(div().flex_1().child(Input::new(&path_input)))
                                    .when_some(browse_button, |row, button| row.child(button)),
                            ),
                    )
                    .child(labeled_input(gettext("Dockerfile"), &dockerfile_input)),
            )
            .footer(
                h_flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(
                        Button::new("cancel-build-image")
                            .label(gettext("Cancel"))
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .child(
                        Button::new("submit-build-image")
                            .primary()
                            .label(gettext("Build"))
                            .on_click(move |_, window, cx| {
                                let tag = tag_input.read(cx).value().trim().to_owned();
                                let path = path_input.read(cx).value().trim().to_owned();
                                let dockerfile =
                                    dockerfile_input.read(cx).value().trim().to_owned();
                                if tag.is_empty() || path.is_empty() {
                                    return;
                                }
                                client.update(cx, |c, cx| {
                                    c.build_image(
                                        opts::ImageBuildOpts {
                                            tag,
                                            path,
                                            dockerfile: if dockerfile.is_empty() {
                                                "Dockerfile".to_owned()
                                            } else {
                                                dockerfile
                                            },
                                            labels: HashMap::new(),
                                        },
                                        cx,
                                    );
                                });
                                window.close_dialog(cx);
                            }),
                    ),
            )
    });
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
