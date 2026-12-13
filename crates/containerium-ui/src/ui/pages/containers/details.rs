use std::time::{SystemTime, UNIX_EPOCH};

use containerium_core::domain::ContainerStatus;
use containerium_core::i18n::gettext;
use containerium_engine::dto;
use gpui::AnyElement;
use gpui::App;
use gpui::Entity;
use gpui::IntoElement;
use gpui::ParentElement;
use gpui::SharedString;
use gpui::Styled;
use gpui::div;
use gpui::prelude::*;
use gpui::px;
use gpui_component::ActiveTheme;
use gpui_component::Icon;
use gpui_component::IconName;
use gpui_component::Sizable;
use gpui_component::StyledExt;
use gpui_component::button::Button;
use gpui_component::h_flex;
use gpui_component::progress::Progress;
use gpui_component::v_flex;

use super::super::super::components::property_table;

use crate::state::ClientEntity;
use crate::ui::components::DetailTab;
use crate::ui::components::terminal_view::TerminalEntity;
use crate::ui::components::{detail_header, detail_page, detail_tabs};
use crate::ui::pages::containers::logs::LogViewerEntity;
use crate::ui::pages::inspect::InspectViewerEntity;

use super::super::container_summary;
use super::super::{format_bytes, short_id};
use super::container_action_status_tag;

pub(in crate::ui::pages) fn overview(
    client: Entity<ClientEntity>,
    client_ref: &ClientEntity,
    id: &str,
    stats: Option<&dto::ContainerStats>,
    network_rates: Option<(u64, u64)>,
    top: Option<&dto::Top>,
    border_color: gpui::Hsla,
    surface: gpui::Hsla,
    muted_fg: gpui::Hsla,
    kube_generation: bool,
    on_switch_tab: impl Fn(DetailTab, &mut gpui::Window, &mut App) + Clone + 'static,
    on_refresh_monitoring: impl Fn(String, &mut App) + Clone + 'static,
) -> AnyElement {
    let mut overview = v_flex().flex_1().gap(px(16.0));
    if let Some(container) = client_ref
        .containers()
        .iter()
        .find(|container| &container_summary(container).id == id)
    {
        let c = container_summary(container);
        let status = ContainerStatus::from(c.status);
        let ports = if c.ports.is_empty() {
            gettext("None")
        } else {
            c.ports
                .iter()
                .map(|p| {
                    p.host_port
                        .map(|host| {
                            format!("{}:{host} → {}/{}", p.host_ip, p.target_port, p.protocol)
                        })
                        .unwrap_or_else(|| format!("{}/{}", p.target_port, p.protocol))
                })
                .collect::<Vec<_>>()
                .join(", ")
        };

        let pod_name = c.pod_id.as_ref().and_then(|pod_id| {
            client_ref
                .pods()
                .iter()
                .find(|pod| &pod.id == pod_id)
                .map(|pod| pod.name.clone())
        });
        let inspection = match container {
            dto::Container::Inspection(inspection) => Some(&inspection.details),
            dto::Container::Summary(_) => None,
        };
        let health_label = match c.health_status {
            dto::HealthStatus::Healthy => gettext("Healthy"),
            dto::HealthStatus::Starting => gettext("Starting"),
            dto::HealthStatus::Unhealthy => gettext("Unhealthy"),
            dto::HealthStatus::Unconfigured => gettext("Unconfigured"),
        };
        let restart_policy = inspection
            .map(|details| match details.restart_policy {
                dto::RestartPolicy::Always => gettext("Always"),
                dto::RestartPolicy::No => gettext("Never"),
                dto::RestartPolicy::OnFailure => gettext("On failure"),
                dto::RestartPolicy::UnlessStopped => gettext("Unless stopped"),
            })
            .unwrap_or_else(|| gettext("Unknown"));
        let created = if c.created > 0 {
            let age = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs()
                .saturating_sub(c.created as u64);
            format_age(age)
        } else {
            gettext("Unknown")
        };

        let mut list = property_table()
            .item(gettext("ID"), short_id(&c.id).to_owned(), 1)
            .item(gettext("Name"), c.name.clone(), 1)
            .item(gettext("Created"), created, 1)
            .item(
                gettext("Status"),
                container_action_status_tag(status, client_ref.container_pending_action(id))
                    .into_any_element(),
                1,
            )
            .item(
                gettext("Image"),
                c.image_name
                    .clone()
                    .unwrap_or_else(|| short_id(&c.image_id).to_owned()),
                1,
            )
            .item(gettext("Health Check"), health_label, 1)
            .item(gettext("Restart Policy"), restart_policy, 1)
            .item(gettext("Ports"), ports, 1);
        if let Some(pod_name) = pod_name {
            list = list.item(gettext("Pod"), pod_name, 1);
        }
        if let Some(details) = inspection {
            list = list.item(gettext("Size"), format_bytes(details.size.max(0) as u64), 1);
            if details.up_since > 0 && status == ContainerStatus::Running {
                let uptime = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs()
                    .saturating_sub(details.up_since as u64);
                list = list.item(gettext("Running since"), format_age(uptime), 1);
            }
            if let Some(test) = details
                .health_config
                .as_ref()
                .and_then(|config| config.test.as_ref())
            {
                list = list.item(gettext("Health Command"), test.join(" "), 1);
            }
        }

        overview = overview.child(list);

        if !c.mounts.volumes.is_empty() || !c.mounts.binds.is_empty() {
            overview = overview.child(
                v_flex()
                    .gap(px(8.0))
                    .p(px(12.0))
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(border_color)
                    .child(div().font_semibold().text_sm().child(gettext("Volumes")))
                    .children(c.mounts.volumes.iter().map(|mount| {
                        h_flex()
                            .justify_between()
                            .gap(px(12.0))
                            .text_xs()
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .child(div().font_medium().child(mount.name.clone()))
                                    .child(
                                        div()
                                            .text_color(muted_fg)
                                            .child(mount.params.destination.clone()),
                                    ),
                            )
                            .child(div().text_color(muted_fg).child(if mount.params.rw {
                                "Read/write"
                            } else {
                                "Read only"
                            }))
                    }))
                    .children(c.mounts.binds.iter().map(|mount| {
                        let params = mount.params();
                        h_flex()
                            .justify_between()
                            .gap(px(12.0))
                            .text_xs()
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .child(div().font_medium().child(params.source.clone()))
                                    .child(
                                        div()
                                            .text_color(muted_fg)
                                            .child(params.destination.clone()),
                                    ),
                            )
                            .child(div().text_color(muted_fg).child(if params.rw {
                                "Read/write"
                            } else {
                                "Read only"
                            }))
                    })),
            );
        }

        let mut tools: Vec<AnyElement> = vec![
            utility_card(
                "container-tool-inspect",
                IconName::Inspector,
                gettext("Inspect"),
                gettext("Browse the container configuration and runtime metadata."),
                border_color,
                surface,
                muted_fg,
                {
                    let switch = on_switch_tab.clone();
                    move |window, cx| switch(DetailTab::Inspect, window, cx)
                },
            )
            .into_any_element(),
            utility_card(
                "container-tool-terminal",
                IconName::SquareTerminal,
                gettext("Terminal"),
                gettext("Open an interactive shell inside this running container."),
                border_color,
                surface,
                muted_fg,
                {
                    let switch = on_switch_tab.clone();
                    move |window, cx| switch(DetailTab::Terminal, window, cx)
                },
            )
            .into_any_element(),
            utility_card(
                "container-tool-logs",
                IconName::FileText,
                gettext("Logs"),
                gettext("Read, filter, and follow output from this container."),
                border_color,
                surface,
                muted_fg,
                {
                    let switch = on_switch_tab.clone();
                    move |window, cx| switch(DetailTab::Logs, window, cx)
                },
            )
            .into_any_element(),
        ];
        if status == ContainerStatus::Running {
            tools.push(
                utility_card(
                    "container-tool-processes",
                    IconName::Cpu,
                    gettext("Processes"),
                    gettext("Inspect running processes, CPU usage, and command lines."),
                    border_color,
                    surface,
                    muted_fg,
                    {
                        let switch = on_switch_tab.clone();
                        move |window, cx| switch(DetailTab::Processes, window, cx)
                    },
                )
                .into_any_element(),
            );
        }
        if kube_generation {
            tools.push(
                utility_card(
                    "container-tool-kube-yaml",
                    IconName::FileText,
                    gettext("Kubernetes YAML"),
                    gettext("Generate a Kubernetes manifest from this container."),
                    border_color,
                    surface,
                    muted_fg,
                    {
                        let client = client.clone();
                        let id = id.to_owned();
                        move |_, cx| {
                            client.update(cx, |client, cx| {
                                client.generate_kube_yaml(id.clone(), false, cx)
                            })
                        }
                    },
                )
                .into_any_element(),
            );
        }
        overview = overview.child(
            v_flex()
                .gap(px(8.0))
                .child(
                    v_flex()
                        .gap(px(3.0))
                        .child(div().font_semibold().text_sm().child(gettext("Utilities")))
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted_fg)
                                .child(gettext("Shortcuts for common container tasks.")),
                        ),
                )
                .child(h_flex().flex_wrap().gap(px(8.0)).children(tools)),
        );

        if status == ContainerStatus::Running {
            let cid = c.id.clone();
            overview = overview.child(
                v_flex()
                    .gap(px(10.0))
                    .p(px(12.0))
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(border_color)
                    .child(
                        h_flex()
                            .justify_between()
                            .items_center()
                            .child(
                                div()
                                    .font_semibold()
                                    .text_sm()
                                    .child(SharedString::from(gettext("Resources & Processes"))),
                            )
                            .child(
                                Button::new("refresh-stats")
                                    .outline()
                                    .xsmall()
                                    .label(gettext("Refresh Stats"))
                                    .on_click(move |_, _, cx| {
                                        on_refresh_monitoring(cid.clone(), cx);
                                    }),
                            ),
                    )
                    .when_some(stats, |box_el, st| {
                        let cpu = st.cpu.unwrap_or(0.0).clamp(0.0, 100.0) as f32;
                        let mem_perc = st.mem_perc.unwrap_or(0.0).clamp(0.0, 100.0) as f32;
                        let mem_text = match (st.mem_usage, st.mem_limit) {
                            (Some(u), Some(l)) => format!(
                                "{} / {} ({mem_perc:.1}%)",
                                format_bytes(u),
                                format_bytes(l)
                            ),
                            (Some(u), None) => format_bytes(u),
                            _ => format!("{mem_perc:.1}%"),
                        };

                        box_el
                            .child(
                                v_flex()
                                    .gap(px(4.0))
                                    .child(
                                        h_flex()
                                            .justify_between()
                                            .text_xs()
                                            .child(gettext("CPU"))
                                            .child(format!("{cpu:.1}%")),
                                    )
                                    .child(Progress::new("cpu-progress").value(cpu)),
                            )
                            .child(
                                v_flex()
                                    .gap(px(4.0))
                                    .child(
                                        h_flex()
                                            .justify_between()
                                            .text_xs()
                                            .child(gettext("Memory"))
                                            .child(mem_text),
                                    )
                                    .child(Progress::new("mem-progress").value(mem_perc)),
                            )
                            .child(
                                v_flex().gap(px(4.0)).child(
                                    h_flex()
                                        .justify_between()
                                        .text_xs()
                                        .child(gettext("Network"))
                                        .child(
                                            network_rates
                                                .map(|(rx, tx)| {
                                                    format!(
                                                        "↓ {}/s  ↑ {}/s",
                                                        format_bytes(rx),
                                                        format_bytes(tx)
                                                    )
                                                })
                                                .unwrap_or_else(|| gettext("Waiting for data")),
                                        ),
                                ),
                            )
                            .child(
                                v_flex().gap(px(4.0)).child(
                                    h_flex()
                                        .justify_between()
                                        .text_xs()
                                        .child(gettext("Disk I/O"))
                                        .child(format!(
                                            "↓ {}  ↑ {}",
                                            st.block_input
                                                .map(format_bytes)
                                                .unwrap_or_else(|| "—".into()),
                                            st.block_output
                                                .map(format_bytes)
                                                .unwrap_or_else(|| "—".into())
                                        )),
                                ),
                            )
                    })
                    .when_some(top, |box_el, top_data| {
                        let procs = top_data.processes();
                        box_el.child(
                            v_flex()
                                .gap(px(4.0))
                                .child(div().text_xs().font_semibold().text_color(muted_fg).child(
                                    SharedString::from(format!(
                                        "{} ({})",
                                        gettext("Processes"),
                                        procs.len()
                                    )),
                                ))
                                .children(procs.iter().take(12).map(|p| {
                                    h_flex()
                                        .gap(px(12.0))
                                        .text_xs()
                                        .child(div().w(px(56.0)).child(p.pid.to_string()))
                                        .child(div().w(px(80.0)).child(p.user.clone()))
                                        .child(div().w(px(56.0)).child(format!("{:.1}%", p.cpu)))
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .overflow_hidden()
                                                .child(p.command.clone()),
                                        )
                                })),
                        )
                    }),
            );
        }
    }
    overview.into_any_element()
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_detail(
    client: Entity<ClientEntity>,
    id: &str,
    active_tab: DetailTab,
    stats: Option<&dto::ContainerStats>,
    network_rates: Option<(u64, u64)>,
    top: Option<&dto::Top>,
    log_viewer: Option<&Entity<LogViewerEntity>>,
    terminal_view: Option<&Entity<TerminalEntity>>,
    inspect_viewer: Option<&Entity<InspectViewerEntity>>,
    on_back: impl Fn(&mut App) + 'static,
    on_switch_tab: impl Fn(DetailTab, &mut gpui::Window, &mut App) + Clone + 'static,
    on_refresh_monitoring: impl Fn(String, &mut App) + Clone + 'static,
    cx: &App,
) -> impl IntoElement {
    let client_ref = client.read(cx);
    let found = client_ref
        .containers()
        .iter()
        .find(|container| &container_summary(container).id == id);
    let summary = found.map(|container| container_summary(container));
    let title = summary
        .map(|container| container.name.clone())
        .unwrap_or_else(|| short_id(id).to_owned());
    let status = summary
        .map(|container| ContainerStatus::from(container.status))
        .unwrap_or(ContainerStatus::Unknown);
    let inspection = found.and_then(|container| match container {
        dto::Container::Inspection(inspection) => Some(&inspection.details),
        dto::Container::Summary(_) => None,
    });
    let has_healthcheck = summary.is_some_and(|container| {
        matches!(
            container.health_status,
            dto::HealthStatus::Healthy | dto::HealthStatus::Starting | dto::HealthStatus::Unhealthy
        )
    }) || inspection.is_some_and(|details| details.health_config.is_some());
    let capabilities = client_ref.capabilities().clone();
    let theme = cx.theme();
    let tabs_spec = {
        let mut tabs = vec![
            (
                DetailTab::Overview,
                IconName::LayoutDashboard,
                gettext("Overview").into(),
            ),
            (DetailTab::Logs, IconName::FileText, gettext("Logs").into()),
        ];
        if status == ContainerStatus::Running {
            tabs.push((
                DetailTab::Terminal,
                IconName::SquareTerminal,
                gettext("Terminal").into(),
            ));
            tabs.push((
                DetailTab::Processes,
                IconName::Cpu,
                gettext("Processes").into(),
            ));
        }
        tabs.push((
            DetailTab::Inspect,
            IconName::Inspector,
            gettext("Inspect").into(),
        ));
        tabs
    };
    let tabs = detail_tabs(active_tab, &tabs_spec, on_switch_tab.clone());
    let c = client.clone();
    let controls = super::actions::controls(
        c,
        id.to_owned(),
        title.clone(),
        status,
        client_ref.container_pending_action(id),
    );
    let actions = super::actions::secondary_actions(
        client.clone(),
        id.to_owned(),
        title.clone(),
        has_healthcheck,
        capabilities.manual_health_check,
    );
    let header = detail_header(
        title,
        Some(controls),
        Some(actions),
        tabs,
        theme.border,
        theme.secondary,
        on_back,
    );
    let body = match active_tab {
        DetailTab::Overview => overview(
            client.clone(),
            &client_ref,
            id,
            stats,
            network_rates,
            top,
            theme.border,
            theme.secondary,
            theme.muted_foreground,
            capabilities.kube_generation,
            on_switch_tab.clone(),
            on_refresh_monitoring.clone(),
        ),
        DetailTab::Logs => log_viewer
            .map(|viewer| viewer.clone().into_any_element())
            .unwrap_or_else(|| div().into_any_element()),
        DetailTab::Terminal => terminal_view
            .map(|viewer| viewer.clone().into_any_element())
            .unwrap_or_else(|| div().into_any_element()),
        DetailTab::Processes => process_monitor(
            top,
            theme.border,
            theme.secondary,
            theme.muted_foreground,
            id.to_owned(),
            on_refresh_monitoring,
        ),
        DetailTab::Inspect => inspect_viewer
            .map(|viewer| viewer.clone().into_any_element())
            .unwrap_or_else(|| div().into_any_element()),
        DetailTab::History => div().into_any_element(),
    };
    detail_page(header, body)
}

fn process_monitor(
    top: Option<&dto::Top>,
    border_color: gpui::Hsla,
    surface: gpui::Hsla,
    muted_fg: gpui::Hsla,
    id: String,
    on_refresh: impl Fn(String, &mut App) + 'static,
) -> AnyElement {
    let header = h_flex()
        .justify_between()
        .items_center()
        .child(
            v_flex()
                .gap(px(3.0))
                .child(
                    div()
                        .text_lg()
                        .font_semibold()
                        .child(gettext("Container Processes")),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(muted_fg)
                        .child(gettext("Live process list for this container.")),
                ),
        )
        .child(
            Button::new("refresh-container-processes")
                .outline()
                .xsmall()
                .label(gettext("Refresh"))
                .on_click(move |_, _, cx| on_refresh(id.clone(), cx)),
        );

    let mut panel = v_flex().flex_1().gap(px(12.0)).child(header);

    if let Some(top) = top {
        let table_header = process_row(
            gettext("User"),
            gettext("PID"),
            gettext("PPID"),
            gettext("%CPU"),
            gettext("Elapsed"),
            gettext("TTY"),
            gettext("Time"),
            gettext("Command"),
            border_color,
            muted_fg,
            true,
        );
        let rows = top
            .processes()
            .iter()
            .map(|process| {
                process_row(
                    process.user.clone(),
                    process.pid.to_string(),
                    process.ppid.to_string(),
                    format!("{:.2}", process.cpu),
                    format_duration_ms(process.elapsed),
                    process.tty.clone(),
                    format_duration_ms(process.time),
                    process.command.clone(),
                    border_color,
                    muted_fg,
                    false,
                )
            })
            .collect::<Vec<_>>();

        if rows.is_empty() {
            panel = panel.child(
                div()
                    .p(px(16.0))
                    .text_sm()
                    .text_color(muted_fg)
                    .child(gettext("No process information is available.")),
            );
        } else {
            panel = panel.child(
                v_flex()
                    .w_full()
                    .rounded(px(10.0))
                    .border_1()
                    .border_color(border_color)
                    .bg(surface)
                    .child(table_header)
                    .children(rows),
            );
        }
    } else {
        panel = panel.child(
            div()
                .p(px(16.0))
                .rounded(px(10.0))
                .border_1()
                .border_color(border_color)
                .text_sm()
                .text_color(muted_fg)
                .child(gettext(
                    "Process information is loading. Refresh to try again.",
                )),
        );
    }

    panel.into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn process_row(
    user: impl Into<SharedString>,
    pid: impl Into<SharedString>,
    ppid: impl Into<SharedString>,
    cpu: impl Into<SharedString>,
    elapsed: impl Into<SharedString>,
    tty: impl Into<SharedString>,
    time: impl Into<SharedString>,
    command: impl Into<SharedString>,
    border_color: gpui::Hsla,
    muted_fg: gpui::Hsla,
    heading: bool,
) -> impl IntoElement {
    h_flex()
        .w_full()
        .items_center()
        .gap(px(6.0))
        .px(px(8.0))
        .py(px(8.0))
        .text_xs()
        .when(heading, |row| row.font_semibold().text_color(muted_fg))
        .when(!heading, |row| row.border_t_1().border_color(border_color))
        .child(div().w(px(72.0)).text_ellipsis().child(user.into()))
        .child(div().w(px(38.0)).child(pid.into()))
        .child(div().w(px(42.0)).child(ppid.into()))
        .child(div().w(px(48.0)).child(cpu.into()))
        .child(div().w(px(64.0)).child(elapsed.into()))
        .child(div().w(px(38.0)).child(tty.into()))
        .child(div().w(px(56.0)).child(time.into()))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .child(command.into()),
        )
}

fn format_duration_ms(milliseconds: i64) -> String {
    let seconds = milliseconds.max(0) / 1_000;
    format!(
        "{:02}:{:02}:{:02}",
        seconds / 3_600,
        (seconds / 60) % 60,
        seconds % 60
    )
}

fn utility_card(
    id: &'static str,
    icon: IconName,
    title: impl Into<SharedString>,
    description: impl Into<SharedString>,
    border_color: gpui::Hsla,
    surface: gpui::Hsla,
    muted_fg: gpui::Hsla,
    on_click: impl Fn(&mut gpui::Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .flex_1()
        .min_w(px(220.0))
        .max_w(px(400.0))
        .p(px(12.0))
        .rounded(px(10.0))
        .border_1()
        .border_color(border_color)
        .bg(surface)
        .on_click(move |_, window, cx| on_click(window, cx))
        .child(
            h_flex()
                .items_start()
                .gap(px(10.0))
                .child(Icon::new(icon).size_4().text_color(muted_fg))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap(px(4.0))
                        .child(div().text_sm().font_semibold().child(title.into()))
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted_fg)
                                .child(description.into()),
                        ),
                ),
        )
}

fn format_age(seconds: u64) -> String {
    let days = seconds / 86_400;
    if days > 0 {
        format!("{days} {} {}", gettext("days"), gettext("ago"))
    } else {
        let hours = seconds / 3_600;
        if hours > 0 {
            format!("{hours} {} {}", gettext("hours"), gettext("ago"))
        } else {
            format!("{} {} {}", seconds / 60, gettext("minutes"), gettext("ago"))
        }
    }
}
