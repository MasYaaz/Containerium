use super::*;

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
