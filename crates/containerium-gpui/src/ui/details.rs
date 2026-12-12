use std::time::{SystemTime, UNIX_EPOCH};

use gpui::AnyElement;
use gpui::App;
use gpui::Entity;
use gpui::IntoElement;
use gpui::ParentElement;
use gpui::SharedString;
use gpui::Styled;
use gpui::Window;
use gpui::div;
use gpui::prelude::*;
use gpui::px;
use gpui_component::ActiveTheme;
use gpui_component::IconName;
use gpui_component::Sizable;
use gpui_component::StyledExt;
use gpui_component::button::Button;
use gpui_component::description_list::DescriptionList;
use gpui_component::h_flex;
use gpui_component::progress::Progress;
use gpui_component::scroll::ScrollableElement;
use gpui_component::v_flex;
use pods_core::domain::ContainerStatus;
use pods_core::domain::PodStatus;
use pods_core::i18n::gettext;
use pods_engine::dto;

use crate::state::ClientEntity;

use super::components::{
    IconActionTone, back_button, icon_action_button, page_shell, toolbar_button,
};
use super::dialogs;
use super::log_inspect::InspectViewerEntity;
use super::log_inspect::LogViewerEntity;
use super::panels::SelectedItem;
use super::panels::container_status_tag;
use super::panels::container_summary;
use super::panels::format_bytes;
use super::panels::pod_status_tag;
use super::panels::short_id;
use super::terminal::TerminalEntity;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailsTab {
    Overview,
    Logs,
    Terminal,
    History,
    Inspect,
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

#[allow(clippy::too_many_arguments)]
pub fn render_details_view(
    client: Entity<ClientEntity>,
    selected: &SelectedItem,
    active_tab: DetailsTab,
    stats: Option<&dto::ContainerStats>,
    network_rates: Option<(u64, u64)>,
    top: Option<&dto::Top>,
    log_viewer: Option<&Entity<LogViewerEntity>>,
    terminal_view: Option<&Entity<TerminalEntity>>,
    inspect_viewer: Option<&Entity<InspectViewerEntity>>,
    on_back: impl Fn(&mut App) + 'static,
    on_switch_tab: impl Fn(DetailsTab, &mut Window, &mut App) + Clone + 'static,
    on_refresh_monitoring: impl Fn(String, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let muted_fg = theme.muted_foreground;
    let border_color = theme.border;
    let client_ref = client.read(cx);
    let capabilities = client_ref.capabilities().clone();
    let has_healthcheck = match selected {
        SelectedItem::Container(id) => client_ref
            .containers()
            .iter()
            .find(|container| container_summary(container).id == *id)
            .is_some_and(|container| {
                let summary = container_summary(container);
                matches!(summary.health_status, dto::HealthStatus::Healthy | dto::HealthStatus::Starting | dto::HealthStatus::Unhealthy)
                    || matches!(container, dto::Container::Inspection(inspection) if inspection.details.health_config.is_some())
            }),
        _ => false,
    };

    let (header_title, is_container, is_running_container): (String, bool, bool) = match selected {
        SelectedItem::Container(id) => {
            let found = client_ref
                .containers()
                .iter()
                .map(container_summary)
                .find(|c| &c.id == id);
            let running = found
                .map(|c| ContainerStatus::from(c.status) == ContainerStatus::Running)
                .unwrap_or(false);
            let title = found
                .map(|c| c.name.clone())
                .unwrap_or_else(|| short_id(id).to_owned());
            (title, true, running)
        }
        SelectedItem::Pod(id) => (
            client_ref
                .pods()
                .iter()
                .find(|p| &p.id == id)
                .map(|p| p.name.clone())
                .unwrap_or_else(|| short_id(id).to_owned()),
            false,
            false,
        ),
        SelectedItem::Image(id) => (short_id(id).to_owned(), false, false),
        SelectedItem::Volume(name) => (name.clone(), false, false),
        SelectedItem::None => (String::new(), false, false),
    };

    let mut tabs = h_flex().gap(px(6.0)).flex_wrap().child({
        let sw = on_switch_tab.clone();
        toolbar_button(
            "details-tab-overview",
            IconName::LayoutDashboard,
            gettext("Overview"),
            active_tab == DetailsTab::Overview,
        )
        .on_click(move |_, window, cx| sw(DetailsTab::Overview, window, cx))
    });

    if is_container {
        tabs = tabs.child({
            let sw = on_switch_tab.clone();
            toolbar_button(
                "details-tab-logs",
                IconName::FileText,
                gettext("Logs"),
                active_tab == DetailsTab::Logs,
            )
            .on_click(move |_, window, cx| sw(DetailsTab::Logs, window, cx))
        });

        if is_running_container {
            tabs = tabs.child({
                let sw = on_switch_tab.clone();
                toolbar_button(
                    "details-tab-terminal",
                    IconName::SquareTerminal,
                    gettext("Terminal"),
                    active_tab == DetailsTab::Terminal,
                )
                .on_click(move |_, window, cx| sw(DetailsTab::Terminal, window, cx))
            });
        }
    }

    tabs = tabs.child({
        let sw = on_switch_tab.clone();
        toolbar_button(
            "details-tab-inspect",
            IconName::Inspector,
            gettext("Inspect"),
            active_tab == DetailsTab::Inspect,
        )
        .on_click(move |_, window, cx| sw(DetailsTab::Inspect, window, cx))
    });

    if matches!(selected, SelectedItem::Image(_)) {
        let sw = on_switch_tab.clone();
        tabs = tabs.child(
            toolbar_button(
                "details-tab-history",
                IconName::RotateCw,
                gettext("History"),
                active_tab == DetailsTab::History,
            )
            .on_click(move |_, window, cx| sw(DetailsTab::History, window, cx)),
        );
    }

    let body: AnyElement = match active_tab {
        DetailsTab::Logs => {
            if let Some(lv) = log_viewer {
                lv.clone().into_any_element()
            } else {
                div().into_any_element()
            }
        }
        DetailsTab::Terminal => {
            if let Some(tv) = terminal_view {
                tv.clone().into_any_element()
            } else {
                div().into_any_element()
            }
        }
        DetailsTab::Inspect => {
            if let Some(iv) = inspect_viewer {
                iv.clone().into_any_element()
            } else {
                div().into_any_element()
            }
        }
        DetailsTab::History => {
            let entries = client_ref.image_history();
            v_flex()
                .flex_1()
                .gap(px(8.0))
                .children(entries.iter().map(|entry| {
                    let created = entry
                        .created
                        .map(|time| time.to_string())
                        .unwrap_or_else(|| gettext("Unknown"));
                    let title = entry
                        .tags
                        .first()
                        .cloned()
                        .or_else(|| entry.id.clone())
                        .unwrap_or_else(|| gettext("Image layer"));
                    h_flex()
                        .justify_between()
                        .items_center()
                        .px(px(12.0))
                        .py(px(8.0))
                        .rounded(px(8.0))
                        .border_1()
                        .border_color(border_color)
                        .bg(theme.secondary)
                        .child(
                            v_flex()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .text_sm()
                                        .font_semibold()
                                        .child(SharedString::from(title)),
                                )
                                .child(div().text_xs().text_color(muted_fg).child(
                                    SharedString::from(
                                        entry.created_by.clone().unwrap_or_default(),
                                    ),
                                )),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted_fg)
                                .child(SharedString::from(format!(
                                    "{created} · {}",
                                    entry
                                        .size
                                        .map(format_bytes)
                                        .unwrap_or_else(|| gettext("Unknown size"))
                                ))),
                        )
                }))
                .into_any_element()
        }
        DetailsTab::Overview => {
            let mut overview = v_flex().flex_1().gap(px(16.0));
            match selected {
                SelectedItem::Container(id) => {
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
                                            format!(
                                                "{}:{host} → {}/{}",
                                                p.host_ip, p.target_port, p.protocol
                                            )
                                        })
                                        .unwrap_or_else(|| {
                                            format!("{}/{}", p.target_port, p.protocol)
                                        })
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

                        let mut list = DescriptionList::new()
                            .columns(1)
                            .bordered(true)
                            .item(gettext("ID"), short_id(&c.id).to_owned(), 1)
                            .item(gettext("Name"), c.name.clone(), 1)
                            .item(gettext("Created"), created, 1)
                            .item(
                                gettext("Status"),
                                container_status_tag(status).into_any_element(),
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
                            list = list.item(
                                gettext("Size"),
                                format_bytes(details.size.max(0) as u64),
                                1,
                            );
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
                                    .child(
                                        div().font_semibold().text_sm().child(gettext("Volumes")),
                                    )
                                    .children(c.mounts.volumes.iter().map(|mount| {
                                        h_flex()
                                            .justify_between()
                                            .gap(px(12.0))
                                            .text_xs()
                                            .child(
                                                v_flex()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .child(
                                                        div()
                                                            .font_medium()
                                                            .child(mount.name.clone()),
                                                    )
                                                    .child(
                                                        div().text_color(muted_fg).child(
                                                            mount.params.destination.clone(),
                                                        ),
                                                    ),
                                            )
                                            .child(div().text_color(muted_fg).child(
                                                if mount.params.rw {
                                                    "Read/write"
                                                } else {
                                                    "Read only"
                                                },
                                            ))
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
                                                    .child(
                                                        div()
                                                            .font_medium()
                                                            .child(params.source.clone()),
                                                    )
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
                                            .child(div().font_semibold().text_sm().child(
                                                SharedString::from(gettext(
                                                    "Resources & Processes",
                                                )),
                                            ))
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
                                        let mem_perc =
                                            st.mem_perc.unwrap_or(0.0).clamp(0.0, 100.0) as f32;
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
                                                    .child(
                                                        Progress::new("cpu-progress").value(cpu),
                                                    ),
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
                                                    .child(
                                                        Progress::new("mem-progress")
                                                            .value(mem_perc),
                                                    ),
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
                                                                .unwrap_or_else(|| {
                                                                    gettext("Waiting for data")
                                                                }),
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
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_semibold()
                                                        .text_color(muted_fg)
                                                        .child(SharedString::from(format!(
                                                            "{} ({})",
                                                            gettext("Processes"),
                                                            procs.len()
                                                        ))),
                                                )
                                                .children(procs.iter().take(12).map(|p| {
                                                    h_flex()
                                                        .gap(px(12.0))
                                                        .text_xs()
                                                        .child(
                                                            div()
                                                                .w(px(56.0))
                                                                .child(p.pid.to_string()),
                                                        )
                                                        .child(
                                                            div().w(px(80.0)).child(p.user.clone()),
                                                        )
                                                        .child(
                                                            div()
                                                                .w(px(56.0))
                                                                .child(format!("{:.1}%", p.cpu)),
                                                        )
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
                }
                SelectedItem::Pod(id) => {
                    if let Some(p) = client_ref.pods().iter().find(|p| &p.id == id) {
                        let status = PodStatus::from(p.status);
                        let list = DescriptionList::new()
                            .columns(1)
                            .bordered(true)
                            .item(gettext("ID"), p.id.clone(), 1)
                            .item(gettext("Name"), p.name.clone(), 1)
                            .item(
                                gettext("Status"),
                                pod_status_tag(status).into_any_element(),
                                1,
                            );
                        overview = overview.child(list);
                    }
                }
                SelectedItem::Image(id) => {
                    if let Some(img) = client_ref.images().iter().find(|i| &i.id == id) {
                        let tags = if img.repo_tags.is_empty() {
                            gettext("<none>")
                        } else {
                            img.repo_tags.iter().cloned().collect::<Vec<_>>().join(", ")
                        };
                        let list = DescriptionList::new()
                            .columns(1)
                            .bordered(true)
                            .item(gettext("ID"), img.id.clone(), 1)
                            .item(gettext("Tags"), tags, 1)
                            .item(gettext("Size"), format_bytes(img.size), 1);
                        overview = overview.child(list);
                    }
                }
                SelectedItem::Volume(name) => {
                    if let Some(vol) = client_ref.volumes().iter().find(|v| &v.name == name) {
                        let list = DescriptionList::new()
                            .columns(1)
                            .bordered(true)
                            .item(gettext("Name"), vol.name.clone(), 1)
                            .item(gettext("Driver"), vol.driver.clone(), 1)
                            .item(gettext("Mountpoint"), vol.mountpoint.clone(), 1);
                        overview = overview.child(list);
                    }
                }
                SelectedItem::None => {}
            }
            overview.into_any_element()
        }
    };

    let actions = match selected {
        SelectedItem::Container(id) => {
            let id = id.clone();
            let name = header_title.clone();
            let mut buttons = h_flex().gap(px(6.0)).flex_wrap();
            let c = client.clone();
            let rename_id = id.clone();
            buttons = buttons.child(
                toolbar_button(
                    "rename-container",
                    gpui_kit_assets::IconName::Pencil,
                    gettext("Rename"),
                    false,
                )
                .on_click(move |_, window, cx| {
                    dialogs::open_rename_container_dialog(
                        c.clone(),
                        rename_id.clone(),
                        name.clone(),
                        window,
                        cx,
                    )
                }),
            );
            let c = client.clone();
            let commit_id = id.clone();
            buttons = buttons.child(
                toolbar_button(
                    "commit-container",
                    gpui_kit_assets::IconName::GitCommitHorizontal,
                    gettext("Commit"),
                    false,
                )
                .on_click(move |_, window, cx| {
                    dialogs::open_commit_container_dialog(c.clone(), commit_id.clone(), window, cx)
                }),
            );
            let c = client.clone();
            let upload_id = id.clone();
            buttons = buttons.child(
                toolbar_button(
                    "copy-to-container",
                    gpui_kit_assets::IconName::ArrowDownToLine,
                    gettext("Copy In"),
                    false,
                )
                .on_click(move |_, window, cx| {
                    dialogs::open_container_copy_dialog(
                        c.clone(),
                        upload_id.clone(),
                        true,
                        window,
                        cx,
                    )
                }),
            );
            let c = client.clone();
            let download_id = id.clone();
            buttons = buttons.child(
                toolbar_button(
                    "copy-from-container",
                    gpui_kit_assets::IconName::ArrowUpFromLine,
                    gettext("Copy Out"),
                    false,
                )
                .on_click(move |_, window, cx| {
                    dialogs::open_container_copy_dialog(
                        c.clone(),
                        download_id.clone(),
                        false,
                        window,
                        cx,
                    )
                }),
            );
            if capabilities.manual_health_check && has_healthcheck {
                let c = client.clone();
                let health_id = id.clone();
                buttons = buttons.child(
                    toolbar_button(
                        "healthcheck-container",
                        gpui_kit_assets::IconName::HeartPulse,
                        gettext("Health Check"),
                        false,
                    )
                    .on_click(move |_, _, cx| {
                        c.update(cx, |c, cx| c.healthcheck_container(health_id.clone(), cx))
                    }),
                );
            }
            if capabilities.kube_generation {
                let c = client.clone();
                buttons = buttons.child(
                    toolbar_button(
                        "generate-container-yaml",
                        gpui_kit_assets::IconName::Code,
                        gettext("Kubernetes YAML"),
                        false,
                    )
                    .on_click(move |_, _, cx| {
                        c.update(cx, |c, cx| c.generate_kube_yaml(id.clone(), false, cx))
                    }),
                );
            }
            buttons.into_any_element()
        }
        SelectedItem::Pod(id) if capabilities.kube_generation => {
            let c = client.clone();
            let id = id.clone();
            h_flex()
                .child(
                    toolbar_button(
                        "generate-pod-yaml",
                        gpui_kit_assets::IconName::Code,
                        gettext("Kubernetes YAML"),
                        false,
                    )
                    .on_click(move |_, _, cx| {
                        c.update(cx, |c, cx| c.generate_kube_yaml(id.clone(), true, cx))
                    }),
                )
                .into_any_element()
        }
        SelectedItem::Image(id) => {
            let c = client.clone();
            let tag_id = id.clone();
            let add_tag = toolbar_button(
                "tag-image",
                gpui_kit_assets::IconName::Tag,
                gettext("Add Tag"),
                false,
            )
            .on_click(move |_, window, cx| {
                dialogs::open_image_tag_dialog(c.clone(), tag_id.clone(), window, cx)
            });
            let c = client.clone();
            let untag_id = id.clone();
            let remove_tag = toolbar_button(
                "untag-image",
                gpui_kit_assets::IconName::TagX,
                gettext("Remove Tag"),
                false,
            )
            .on_click(move |_, window, cx| {
                dialogs::open_image_untag_dialog(c.clone(), untag_id.clone(), window, cx)
            });
            let c = client.clone();
            let push_id = id.clone();
            h_flex()
                .gap(px(6.0))
                .child(add_tag)
                .child(remove_tag)
                .child(
                    toolbar_button(
                        "push-image",
                        gpui_kit_assets::IconName::ArrowUp,
                        gettext("Push"),
                        true,
                    )
                    .on_click(move |_, window, cx| {
                        dialogs::open_push_image_dialog(c.clone(), push_id.clone(), window, cx)
                    }),
                )
                .into_any_element()
        }
        _ => div().into_any_element(),
    };

    let controls = match selected {
        SelectedItem::Container(id) => {
            let id = id.clone();
            let status = client_ref
                .containers()
                .iter()
                .map(container_summary)
                .find(|container| container.id == id)
                .map(|container| ContainerStatus::from(container.status))
                .unwrap_or(ContainerStatus::Unknown);
            let mut controls = h_flex()
                .items_center()
                .flex_wrap()
                .justify_end()
                .gap(px(6.0));
            if status.can_start() {
                let c = client.clone();
                let action_id = id.clone();
                controls = controls.child(
                    icon_action_button(
                        "details-start-container",
                        IconName::Play,
                        gettext("Start container"),
                        IconActionTone::Primary,
                    )
                    .on_click(move |_, _, cx| {
                        c.update(cx, |c, cx| c.start_container(action_id.clone(), cx));
                    }),
                );
            }
            if status.can_restart() {
                let c = client.clone();
                let action_id = id.clone();
                controls = controls.child(
                    icon_action_button(
                        "details-restart-container",
                        IconName::RefreshCw,
                        gettext("Restart container"),
                        IconActionTone::Quiet,
                    )
                    .on_click(move |_, _, cx| {
                        c.update(cx, |c, cx| c.restart_container(action_id.clone(), cx));
                    }),
                );
            }
            if status.can_stop() {
                let c = client.clone();
                let action_id = id.clone();
                controls = controls.child(
                    icon_action_button(
                        "details-stop-container",
                        IconName::Square,
                        gettext("Stop container"),
                        IconActionTone::Quiet,
                    )
                    .on_click(move |_, _, cx| {
                        c.update(cx, |c, cx| c.stop_container(action_id.clone(), cx));
                    }),
                );
            }
            if status.can_pause() {
                let c = client.clone();
                let action_id = id.clone();
                controls = controls.child(
                    icon_action_button(
                        "details-pause-container",
                        IconName::Pause,
                        gettext("Pause container"),
                        IconActionTone::Quiet,
                    )
                    .on_click(move |_, _, cx| {
                        c.update(cx, |c, cx| c.pause_container(action_id.clone(), cx));
                    }),
                );
            }
            if status.can_resume() {
                let c = client.clone();
                let action_id = id.clone();
                controls = controls.child(
                    icon_action_button(
                        "details-resume-container",
                        IconName::Play,
                        gettext("Resume container"),
                        IconActionTone::Primary,
                    )
                    .on_click(move |_, _, cx| {
                        c.update(cx, |c, cx| c.unpause_container(action_id.clone(), cx));
                    }),
                );
            }
            if status.can_force_delete() {
                let c = client.clone();
                let action_id = id.clone();
                let name = header_title.clone();
                controls = controls.child(
                    icon_action_button(
                        "details-delete-container",
                        gpui_kit_assets::IconName::Trash,
                        gettext("Delete container"),
                        IconActionTone::Danger,
                    )
                    .on_click(move |_, window, cx| {
                        let c2 = c.clone();
                        let delete_id = action_id.clone();
                        dialogs::open_confirm_dialog(
                            gettext("Delete Container"),
                            format!("{} {name}?", gettext("Delete")),
                            gettext("Delete"),
                            move |cx| {
                                c2.update(cx, |c, cx| {
                                    c.delete_container(delete_id.clone(), true, cx)
                                })
                            },
                            window,
                            cx,
                        );
                    }),
                );
            }
            controls.into_any_element()
        }
        _ => div().into_any_element(),
    };
    let has_secondary_actions = matches!(
        selected,
        SelectedItem::Container(_) | SelectedItem::Image(_)
    ) || matches!(selected, SelectedItem::Pod(_) if capabilities.kube_generation);

    let (body, secondary_actions) = (body, actions);

    page_shell()
        .max_w(px(640.0))
        .self_center()
        .child(
            v_flex()
                .w_full()
                .gap(px(10.0))
                .child(
                    h_flex()
                        .w_full()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap(px(10.0))
                        .child(
                            h_flex()
                                .min_w_0()
                                .items_center()
                                .gap(px(10.0))
                                .child(
                                    back_button("details-back", gettext("Back"))
                                        .on_click(move |_, _, cx| on_back(cx)),
                                )
                                .child(
                                    div()
                                        .min_w_0()
                                        .text_xl()
                                        .font_semibold()
                                        .text_ellipsis()
                                        .child(SharedString::from(header_title)),
                                ),
                        )
                        .when(is_container, |header| {
                            header.child(
                                div()
                                    .p(px(4.0))
                                    .rounded(px(10.0))
                                    .border_1()
                                    .border_color(border_color)
                                    .bg(theme.secondary)
                                    .child(controls),
                            )
                        }),
                )
                .child(
                    h_flex()
                        .w_full()
                        .flex_wrap()
                        .items_center()
                        .gap(px(8.0))
                        .when(has_secondary_actions, |row| {
                            row.child(
                                div()
                                    .p(px(4.0))
                                    .rounded(px(10.0))
                                    .border_1()
                                    .border_color(border_color)
                                    .bg(theme.secondary)
                                    .child(secondary_actions),
                            )
                        }),
                )
                .child(
                    div()
                        .w_full()
                        .border_b_1()
                        .border_color(border_color)
                        .pb(px(8.0))
                        .child(tabs),
                ),
        )
        .child(
            div()
                .id("details-content-scroll")
                .flex_1()
                .min_h_0()
                .min_w_0()
                .pr(px(12.0))
                .overflow_y_scrollbar()
                .child(body),
        )
}
