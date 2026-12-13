use std::time::{SystemTime, UNIX_EPOCH};

use gpui::AnyElement;
use gpui::App;
use gpui::IntoElement;
use gpui::ParentElement;
use gpui::SharedString;
use gpui::Styled;
use gpui::div;
use gpui::prelude::*;
use gpui::px;
use gpui_component::Sizable;
use gpui_component::StyledExt;
use gpui_component::button::Button;
use gpui_component::h_flex;
use gpui_component::progress::Progress;
use gpui_component::v_flex;
use pods_core::domain::ContainerStatus;
use pods_core::i18n::gettext;
use pods_engine::dto;

use super::super::super::components::property_table;

use crate::state::ClientEntity;

use super::super::container_summary;
use super::super::{format_bytes, short_id};
use super::container_status_tag;

pub(in crate::ui::pages) fn overview(
    client_ref: &ClientEntity,
    id: &str,
    stats: Option<&dto::ContainerStats>,
    network_rates: Option<(u64, u64)>,
    top: Option<&dto::Top>,
    border_color: gpui::Hsla,
    muted_fg: gpui::Hsla,
    on_refresh_monitoring: impl Fn(String, &mut App) + 'static,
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
