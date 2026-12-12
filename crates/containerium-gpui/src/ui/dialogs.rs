use std::collections::HashMap;

use ashpd::desktop::file_chooser::OpenFileRequest;
use gpui::App;
use gpui::AppContext;
use gpui::Entity;
use gpui::ParentElement;
use gpui::Styled;
use gpui::Window;
use gpui::div;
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
use pods_engine::dto;
use pods_engine::opts;

use crate::state::ClientEntity;

fn file_uri_to_path(uri: &str) -> String {
    let raw = uri.strip_prefix("file://").unwrap_or(uri);
    let mut bytes = Vec::with_capacity(raw.len());
    let raw_bytes = raw.as_bytes();
    let mut i = 0;
    while i < raw_bytes.len() {
        if raw_bytes[i] == b'%'
            && i + 2 < raw_bytes.len()
            && let Ok(hex) = std::str::from_utf8(&raw_bytes[i + 1..i + 3])
            && let Ok(val) = u8::from_str_radix(hex, 16)
        {
            bytes.push(val);
            i += 3;
            continue;
        }
        bytes.push(raw_bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

fn labeled_input(label: String, input: &Entity<InputState>) -> impl gpui::IntoElement {
    v_flex()
        .gap(px(4.0))
        .child(div().text_sm().font_semibold().child(label))
        .child(Input::new(input))
}

pub fn open_create_container_dialog(
    client: Entity<ClientEntity>,
    window: &mut Window,
    cx: &mut App,
) {
    let image_input =
        cx.new(|cx| InputState::new(window, cx).placeholder("docker.io/library/alpine:latest"));
    let name_input =
        cx.new(|cx| InputState::new(window, cx).placeholder(gettext("Optional container name")));
    let cmd_input = cx.new(|cx| {
        InputState::new(window, cx).placeholder(gettext("Optional command (e.g. /bin/sh)"))
    });
    let ports_input = cx.new(|cx| {
        InputState::new(window, cx).placeholder(gettext("Optional ports (e.g. 8080:80, 8443:443)"))
    });
    let env_input = cx.new(|cx| {
        InputState::new(window, cx).placeholder(gettext("Optional env (e.g. FOO=bar, BAZ=1)"))
    });

    window.open_dialog(cx, move |dialog, _window, _cx| {
        let image_input = image_input.clone();
        let name_input = name_input.clone();
        let cmd_input = cmd_input.clone();
        let ports_input = ports_input.clone();
        let env_input = env_input.clone();
        let client = client.clone();

        dialog
            .title(gettext("Create Container"))
            .child(
                v_flex()
                    .gap(px(10.0))
                    .child(labeled_input(gettext("Image"), &image_input))
                    .child(labeled_input(gettext("Name"), &name_input))
                    .child(labeled_input(gettext("Command"), &cmd_input))
                    .child(labeled_input(gettext("Port Mappings"), &ports_input))
                    .child(labeled_input(gettext("Environment Variables"), &env_input)),
            )
            .footer(
                h_flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(
                        Button::new("cancel-create-container")
                            .label(gettext("Cancel"))
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .child(
                        Button::new("submit-create-container")
                            .primary()
                            .label(gettext("Create & Start"))
                            .on_click(move |_, window, cx| {
                                let image = image_input.read(cx).value().trim().to_owned();
                                if image.is_empty() {
                                    return;
                                }

                                let mut create_opts = opts::ContainerCreateOpts {
                                    image,
                                    ..Default::default()
                                };

                                let name = name_input.read(cx).value().trim().to_owned();
                                if !name.is_empty() {
                                    create_opts.name = name;
                                }

                                let cmd_str = cmd_input.read(cx).value().trim().to_owned();
                                if !cmd_str.is_empty() {
                                    create_opts.cmd = Some(
                                        cmd_str.split_whitespace().map(str::to_owned).collect(),
                                    );
                                }

                                let ports_str = ports_input.read(cx).value().trim().to_owned();
                                for entry in ports_str
                                    .split(',')
                                    .map(str::trim)
                                    .filter(|s| !s.is_empty())
                                {
                                    if let Some((host, target)) = entry.split_once(':')
                                        && let (Ok(h), Ok(t)) = (
                                            host.trim().parse::<u16>(),
                                            target.trim().parse::<u16>(),
                                        )
                                    {
                                        create_opts.ports.push(dto::PortBinding {
                                            host_ip: String::new(),
                                            host_port: Some(h),
                                            target_port: t,
                                            protocol: dto::PortMappingProtocol::Tcp,
                                        });
                                    }
                                }

                                let env_str = env_input.read(cx).value().trim().to_owned();
                                let mut env_map = HashMap::new();
                                for entry in
                                    env_str.split(',').map(str::trim).filter(|s| !s.is_empty())
                                {
                                    if let Some((k, v)) = entry.split_once('=') {
                                        env_map.insert(k.trim().to_owned(), v.trim().to_owned());
                                    }
                                }
                                create_opts.env = env_map;

                                client.update(cx, |c, cx| {
                                    c.create_container(create_opts, true, cx);
                                });
                                window.close_dialog(cx);
                            }),
                    ),
            )
    });
}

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
        let browse_path_input = path_input.clone();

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
                                    .child(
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
                                                        {
                                                            let path_str =
                                                                file_uri_to_path(uri.as_str());
                                                            let _ = cx.update(|window, cx| {
                                                                path_input.update(cx, |st, cx| {
                                                                    st.set_value(
                                                                        path_str, window, cx,
                                                                    );
                                                                });
                                                            });
                                                        }
                                                    })
                                                    .detach();
                                            }),
                                    ),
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

pub fn open_image_tag_dialog(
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
            .title(gettext("Tag Image"))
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
                        Button::new("cancel-tag-image")
                            .label(gettext("Cancel"))
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .child(
                        Button::new("submit-tag-image")
                            .primary()
                            .label(gettext("Tag"))
                            .on_click(move |_, window, cx| {
                                let repo = repo_input.read(cx).value().trim().to_owned();
                                let tag = tag_input.read(cx).value().trim().to_owned();
                                if repo.is_empty() || tag.is_empty() {
                                    return;
                                }
                                client.update(cx, |client, cx| {
                                    client.tag_image(id.clone(), repo, tag, cx)
                                });
                                window.close_dialog(cx);
                            }),
                    ),
            )
    });
}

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

pub fn open_push_image_dialog(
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
            .title(gettext("Push Image"))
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
                        Button::new("cancel-push-image")
                            .label(gettext("Cancel"))
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .child(
                        Button::new("submit-push-image")
                            .primary()
                            .label(gettext("Push"))
                            .on_click(move |_, window, cx| {
                                let repo = repo_input.read(cx).value().trim().to_owned();
                                let tag = tag_input.read(cx).value().trim().to_owned();
                                if repo.is_empty() || tag.is_empty() {
                                    return;
                                }
                                client.update(cx, |client, cx| {
                                    client.push_image(id.clone(), repo, tag, cx)
                                });
                                window.close_dialog(cx);
                            }),
                    ),
            )
    });
}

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

pub fn open_prune_confirm_dialog(
    title: String,
    message: String,
    on_confirm: impl Fn(&mut App) + Clone + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    open_confirm_dialog(title, message, gettext("Prune"), on_confirm, window, cx);
}

pub fn open_confirm_dialog(
    title: String,
    message: String,
    confirm_label: String,
    on_confirm: impl Fn(&mut App) + Clone + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    window.open_dialog(cx, move |dialog, _window, _cx| {
        let on_confirm = on_confirm.clone();
        let confirm_label = confirm_label.clone();
        dialog
            .title(title.clone())
            .child(div().text_sm().child(message.clone()))
            .footer(
                h_flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(
                        Button::new("cancel-action-confirm")
                            .label(gettext("Cancel"))
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .child(
                        Button::new("confirm-action-confirm")
                            .danger()
                            .label(confirm_label)
                            .on_click(move |_, window, cx| {
                                on_confirm(cx);
                                window.close_dialog(cx);
                            }),
                    ),
            )
    });
}
