use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use containerium_core::domain::ContainerStatus;
use containerium_core::i18n::gettext;
use containerium_core::rt::Pipe;
use containerium_engine::Engine;
use containerium_engine::dto;
use containerium_engine::opts;
use containerium_engine::opts::LogsOpts;
use futures::StreamExt;
use gpui::AnyElement;
use gpui::App;
use gpui::ClipboardItem;
use gpui::ElementId;
use gpui::Entity;
use gpui::Hsla;
use gpui::IntoElement;
use gpui::ParentElement;
use gpui::Render;
use gpui::SharedString;
use gpui::StatefulInteractiveElement;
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
use gpui_component::button::ButtonVariants;
use gpui_component::h_flex;
use gpui_component::input::Input;
use gpui_component::input::InputState;
use gpui_component::progress::Progress;
use gpui_component::scroll::ScrollableElement;
use gpui_component::tag::Tag;
use gpui_component::v_flex;
use gpui_component::v_virtual_list;

use crate::state::ClientEntity;
use crate::state::ResourceAction;
use crate::ui::components::confirm_dialog::open_prune_confirm_dialog;
use crate::ui::components::status_badge::{StatusBadge, StatusBadgeTone, status_badge};
use crate::ui::components::terminal_view::TerminalEntity;
use crate::ui::components::{
    ActionSize, ContainerActionButtons, ContainerActionDialogs, DetailTab, IconActionTone,
    container_detail_actions, detail_header, detail_page, detail_tabs, empty_state,
    icon_action_button, page_shell, page_title, pending_resource_state, property_table,
    resource_actions, resource_row, resource_summary, status_transition,
};
use crate::ui::pages::inspect::InspectViewerEntity;
use crate::ui::pages::{SelectedItem, container_summary, format_bytes, short_id};

mod dialogs;

use dialogs as container_dialogs;

fn action_dialogs() -> ContainerActionDialogs {
    ContainerActionDialogs {
        rename: container_dialogs::open_rename_container_dialog,
        commit: container_dialogs::open_commit_container_dialog,
    }
}

fn container_status_tag(status: ContainerStatus) -> StatusBadge {
    let tone = match status {
        ContainerStatus::Running => StatusBadgeTone::Success,
        ContainerStatus::Paused => StatusBadgeTone::Warning,
        ContainerStatus::Dead | ContainerStatus::Exited | ContainerStatus::Stopped => {
            StatusBadgeTone::Danger
        }
        _ if status.is_transition() => StatusBadgeTone::Info,
        _ => StatusBadgeTone::Neutral,
    };
    status_badge(status.to_string(), tone)
}

fn container_action_status_tag(
    status: ContainerStatus,
    pending: Option<ResourceAction>,
) -> StatusBadge {
    if pending == Some(ResourceAction::Stop) {
        status_badge(gettext("Stopping"), StatusBadgeTone::Info)
    } else {
        container_status_tag(status)
    }
}

struct ContainerRowItem {
    id: String,
    name: String,
    image: String,
    status: ContainerStatus,
    pod: Option<String>,
    pending: Option<ResourceAction>,
}

fn container_item(
    container: &dto::Container,
    pod_names: &HashMap<String, String>,
    client_ref: &ClientEntity,
) -> ContainerRowItem {
    let c = container_summary(container);
    ContainerRowItem {
        id: c.id.clone(),
        name: c.name.clone(),
        image: c
            .image_name
            .clone()
            .unwrap_or_else(|| short_id(&c.image_id).to_owned()),
        status: ContainerStatus::from(c.status),
        pod: c.pod_id.as_ref().and_then(|id| pod_names.get(id).cloned()),
        pending: client_ref.container_pending_action(&c.id),
    }
}

fn render_container_grid<V: Render>(
    view: Entity<V>,
    client: Entity<ClientEntity>,
    metrics: HashMap<String, dto::ContainerStats>,
    network_rates: HashMap<String, (u64, u64)>,
    items: Vec<ContainerRowItem>,
    on_select: impl Fn(SelectedItem, &mut App) + Clone + 'static,
    border_color: Hsla,
    muted_fg: Hsla,
    secondary_bg: Hsla,
) -> impl IntoElement {
    let rows = items.len().div_ceil(2);
    let sizes = vec![gpui::size(px(0.0), px(242.0)); rows];
    v_virtual_list(
        view,
        "containers-grid",
        sizes.into(),
        move |_this, visible, _window, _cx| {
            visible
                .map(|row_ix| -> AnyElement {
                    let tile = |ix: usize| -> AnyElement {
                        let item = &items[ix];
                        let id = item.id.clone();
                        let name = item.name.clone();
                        let image_label = item
                            .image
                            .rsplit('/')
                            .next()
                            .unwrap_or(&item.image)
                            .to_owned();
                        let status = item.status;
                        let pending = item.pending;
                        let pod = item.pod.clone();
                        // Stats are cached independently from the container list and
                        // can outlive a stop operation. Never show those stale values
                        // for a container whose latest engine state is not running.
                        let show_live_stats =
                            status == ContainerStatus::Running && pending.is_none();
                        let stats = show_live_stats.then(|| metrics.get(&id).cloned()).flatten();
                        let rates = show_live_stats
                            .then(|| network_rates.get(&id).copied())
                            .flatten();
                        let select = on_select.clone();
                        let select_id = id.clone();
                        let client = client.clone();
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .h(px(228.0))
                            .p(px(14.0))
                            .gap(px(9.0))
                            .rounded(px(12.0))
                            .border_1()
                            .border_color(border_color)
                            .bg(secondary_bg)
                            .id(("container-card", ix))
                            .on_click(move |_, _, cx| {
                                select(SelectedItem::Container(select_id.clone()), cx);
                            })
                            .child(
                                h_flex()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(6.0))
                                    .child(
                                        h_flex()
                                            .flex_1()
                                            .min_w_0()
                                            .gap(px(8.0))
                                            .items_center()
                                            .child(
                                                gpui_component::Icon::new(IconName::HardDrive)
                                                    .size_4()
                                                    .text_color(muted_fg),
                                            )
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .text_sm()
                                                    .font_semibold()
                                                    .child(SharedString::from(name.clone())),
                                            ),
                                    )
                                    .child(
                                        h_flex()
                                            .gap(px(4.0))
                                            .items_center()
                                            .child(status_transition(
                                                container_action_status_tag(status, pending),
                                                "container",
                                                &id,
                                                &format!("{status:?}"),
                                            ))
                                            .child(grid_rename_button(
                                                ix,
                                                client.clone(),
                                                id.clone(),
                                                name.clone(),
                                            )),
                                    ),
                            )
                            .child(
                                div()
                                    .w_full()
                                    .text_sm()
                                    .text_color(muted_fg)
                                    .whitespace_nowrap()
                                    .font_medium()
                                    .child(SharedString::from(format!("Image: {image_label}"))),
                            )
                            .child(
                                v_flex()
                                    .flex_1()
                                    .justify_center()
                                    .gap(px(6.0))
                                    .when_some(pending, |resource, action| {
                                        resource.child(pending_resource_state(action))
                                    })
                                    .child(grid_card_body(
                                        status,
                                        pending,
                                        stats.as_ref(),
                                        rates,
                                        ix,
                                        muted_fg,
                                    )),
                            )
                            .child(
                                h_flex()
                                    .justify_between()
                                    .items_center()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(muted_fg)
                                            .child(SharedString::from(short_id(&id).to_owned())),
                                    )
                                    .when_some(pod, |row, pod_name| {
                                        row.child(Tag::secondary().small().child(pod_name))
                                    })
                                    .child(
                                        ContainerActionButtons::new(
                                            "grid",
                                            ix,
                                            id.clone(),
                                            name.clone(),
                                            status,
                                            pending,
                                            client.clone(),
                                        )
                                        .size(ActionSize::Compact),
                                    ),
                            )
                            .into_any_element()
                    };
                    let first = tile(row_ix * 2);
                    h_flex()
                        .w_full()
                        .gap(px(8.0))
                        .child(first)
                        .when(row_ix * 2 + 1 < items.len(), |row| {
                            row.child(tile(row_ix * 2 + 1))
                        })
                        .into_any_element()
                })
                .collect()
        },
    )
    .flex_1()
    .max_w(px(620.0))
    .self_center()
}

fn grid_rename_button(ix: usize, client: Entity<ClientEntity>, id: String, name: String) -> Button {
    Button::new(("edit-grid-container", ix))
        .ghost()
        .xsmall()
        .icon(IconName::Settings2)
        .tooltip(gettext("Rename container"))
        .accessibility_label(gettext("Rename container"))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            container_dialogs::open_rename_container_dialog(
                client.clone(),
                id.clone(),
                name.clone(),
                window,
                cx,
            );
        })
}

fn grid_card_body(
    status: ContainerStatus,
    pending: Option<ResourceAction>,
    stats: Option<&dto::ContainerStats>,
    rates: Option<(u64, u64)>,
    ix: usize,
    muted_fg: Hsla,
) -> AnyElement {
    if pending.is_some() {
        // Keep the loading indicator visible, but hide resource values until
        // the action completes.
        return div().into_any_element();
    }
    if status != ContainerStatus::Running {
        if stats.is_none() {
            return v_flex()
                .justify_center()
                .text_xs()
                .text_color(muted_fg)
                .child(gettext(
                    "Resource stats are available while the container is running",
                ))
                .into_any_element();
        }
        return div().into_any_element();
    }

    let cpu = stats.and_then(|s| s.cpu).unwrap_or(0.0).clamp(0.0, 100.0) as f32;
    let cpu_label = stats
        .and_then(|s| s.cpu)
        .map(|v| format!("{v:.1}%"))
        .unwrap_or_else(|| "—".to_owned());
    let mem = stats
        .and_then(|s| s.mem_perc)
        .unwrap_or(0.0)
        .clamp(0.0, 100.0) as f32;
    let mem_label = match stats {
        Some(s) => match (s.mem_usage, s.mem_limit) {
            (Some(u), Some(l)) => format!("{} / {}", format_bytes(u), format_bytes(l)),
            (Some(u), None) => format_bytes(u),
            _ => "—".to_owned(),
        },
        None => "—".to_owned(),
    };
    let net_in = rates
        .map(|r| format!("↓ {}/s", format_bytes(r.0)))
        .unwrap_or_else(|| "↓ —/s".to_owned());
    let net_out = rates
        .map(|r| format!("↑ {}/s", format_bytes(r.1)))
        .unwrap_or_else(|| "↑ —/s".to_owned());
    v_flex()
        .gap(px(6.0))
        .child(
            v_flex()
                .gap(px(3.0))
                .child(
                    h_flex()
                        .justify_between()
                        .text_xs()
                        .text_color(muted_fg)
                        .child(gettext("CPU"))
                        .child(cpu_label),
                )
                .child(Progress::new(("container-cpu", ix)).value(cpu)),
        )
        .child(
            v_flex()
                .gap(px(3.0))
                .child(
                    h_flex()
                        .justify_between()
                        .text_xs()
                        .text_color(muted_fg)
                        .child(gettext("Memory"))
                        .child(mem_label),
                )
                .child(Progress::new(("container-memory", ix)).value(mem)),
        )
        .child(
            h_flex()
                .justify_between()
                .text_xs()
                .text_color(muted_fg)
                .child(net_in)
                .child(net_out),
        )
        .into_any_element()
}

fn render_container_row(
    ix: usize,
    item: &ContainerRowItem,
    client: Entity<ClientEntity>,
    on_select: impl Fn(SelectedItem, &mut App) + Clone + 'static,
    border_color: Hsla,
    muted_fg: Hsla,
    secondary_bg: Hsla,
) -> AnyElement {
    let status = item.status;
    let pending = item.pending;
    let cid = item.id.clone();
    let name = item.name.clone();
    let image = item.image.clone();
    let select_row = on_select;
    let select_id = cid.clone();

    resource_row(border_color, secondary_bg)
        .id(("container-list-row", ix))
        .on_click(move |_, _, cx| {
            select_row(SelectedItem::Container(select_id.clone()), cx);
        })
        .child(resource_summary(
            h_flex()
                .gap(px(8.0))
                .items_center()
                .child(
                    div()
                        .font_semibold()
                        .text_sm()
                        .child(SharedString::from(name.clone())),
                )
                .child(status_transition(
                    container_action_status_tag(status, pending),
                    "container",
                    &cid,
                    &format!("{status:?}"),
                )),
            format!("{} • {}", image, short_id(&cid)),
            muted_fg,
        ))
        .child(
            resource_actions().child(
                ContainerActionButtons::new(
                    "row",
                    ix,
                    cid.clone(),
                    name.clone(),
                    status,
                    pending,
                    client,
                )
                .size(ActionSize::Compact),
            ),
        )
        .into_any_element()
}

pub fn render_containers_panel<V: Render>(
    view: Entity<V>,
    client: Entity<ClientEntity>,
    metrics: &HashMap<String, dto::ContainerStats>,
    network_rates: &HashMap<String, (u64, u64)>,
    search_input: &Entity<InputState>,
    only_running: bool,
    sort_by_image: bool,
    sort_descending: bool,
    grid_view: bool,
    running_first: bool,
    on_toggle_running: impl Fn(&mut App) + 'static,
    on_toggle_sort_attribute: impl Fn(&mut App) + 'static,
    on_toggle_sort_direction: impl Fn(&mut App) + 'static,
    on_toggle_view: impl Fn(&mut App) + 'static,
    on_toggle_running_first: impl Fn(&mut App) + 'static,
    on_select: impl Fn(SelectedItem, &mut App) + Clone + 'static,
    cx: &App,
) -> impl IntoElement {
    let query = search_input.read(cx).value().to_lowercase();
    let client_ref = client.read(cx);
    let pod_names: HashMap<String, String> = client_ref
        .pods()
        .iter()
        .map(|pod| (pod.id.clone(), pod.name.clone()))
        .collect();
    let mut items: Vec<ContainerRowItem> = client_ref
        .containers()
        .iter()
        .filter(|container| !container_summary(container).is_infra)
        .filter(|container| {
            let c = container_summary(container);
            let status = ContainerStatus::from(c.status);
            if only_running && status != ContainerStatus::Running {
                return false;
            }
            if query.is_empty() {
                return true;
            }
            c.name.to_lowercase().contains(&query)
                || c.image_name
                    .as_deref()
                    .unwrap_or_default()
                    .to_lowercase()
                    .contains(&query)
                || c.id.to_lowercase().contains(&query)
        })
        .map(|container| container_item(container, &pod_names, client_ref))
        .collect();

    items.sort_by(|left, right| {
        if running_first && left.status != right.status {
            if left.status == ContainerStatus::Running {
                return std::cmp::Ordering::Less;
            }
            if right.status == ContainerStatus::Running {
                return std::cmp::Ordering::Greater;
            }
        }
        let order = if sort_by_image {
            left.image.to_lowercase().cmp(&right.image.to_lowercase())
        } else {
            left.name.to_lowercase().cmp(&right.name.to_lowercase())
        };
        if sort_descending {
            order.reverse()
        } else {
            order
        }
    });

    let count = items.len();
    let theme = cx.theme();
    let border_color = theme.border;
    let muted_fg = theme.muted_foreground;
    let secondary_bg = theme.secondary;

    page_shell()
        .child(
            v_flex()
                .gap(px(10.0))
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .gap(px(12.0))
                        .child(
                            v_flex()
                                .gap(px(3.0))
                                .child(page_title(gettext("Containers")))
                                .child(div().text_xs().text_color(muted_fg).child(
                                    SharedString::from(format!(
                                        "{count} {}",
                                        gettext("containers")
                                    )),
                                )),
                        )
                        .child(
                            h_flex()
                                .gap(px(8.0))
                                .items_center()
                                .child(div().text_xs().text_color(muted_fg).child(
                                    SharedString::from(format!("{count} {}", gettext("shown"))),
                                ))
                                .child({
                                    let c = client.clone();
                                    Button::new("toolbar-prune-containers")
                                        .outline()
                                        .small()
                                        .icon(gpui_kit_assets::IconName::Trash)
                                        .tooltip(gettext("Prune stopped containers"))
                                        .accessibility_label(gettext("Prune containers"))
                                        .on_click(move |_, window, cx| {
                                            let c2 = c.clone();
                                            open_prune_confirm_dialog(
                                                gettext("Prune Containers"),
                                                gettext("Remove all stopped containers?"),
                                                move |cx| {
                                                    c2.update(cx, |cl, cx| {
                                                        cl.prune_containers(
                                                            opts::ContainersPruneOpts::default(),
                                                            cx,
                                                        )
                                                    });
                                                },
                                                window,
                                                cx,
                                            );
                                        })
                                })
                                .child({
                                    let c = client.clone();
                                    Button::new("toolbar-create-container")
                                        .primary()
                                        .small()
                                        .icon(IconName::Plus)
                                        .tooltip(gettext("Create container"))
                                        .accessibility_label(gettext("Create container"))
                                        .on_click(move |_, window, cx| {
                                            container_dialogs::open_create_container_dialog(
                                                c.clone(),
                                                window,
                                                cx,
                                            )
                                        })
                                }),
                        ),
                )
                .child(
                    h_flex()
                        .w_full()
                        .gap(px(8.0))
                        .items_center()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(Input::new(search_input).small()),
                        )
                        .child(
                            Button::new("sort-container-attribute")
                                .outline()
                                .small()
                                .icon(IconName::SortAscending)
                                .tooltip(if sort_by_image {
                                    gettext("Sort: Image")
                                } else {
                                    gettext("Sort: Name")
                                })
                                .accessibility_label(gettext("Toggle container sort field"))
                                .on_click(move |_, _, cx| on_toggle_sort_attribute(cx)),
                        )
                        .child(
                            Button::new("sort-container-direction")
                                .ghost()
                                .small()
                                .icon(if sort_descending {
                                    IconName::ArrowDown
                                } else {
                                    IconName::ArrowUp
                                })
                                .accessibility_label(gettext("Toggle sort direction"))
                                .tooltip(gettext("Toggle sort direction"))
                                .on_click(move |_, _, cx| on_toggle_sort_direction(cx)),
                        )
                        .child(
                            Button::new("toggle-container-view")
                                .ghost()
                                .small()
                                .icon(if grid_view {
                                    IconName::LayoutDashboard
                                } else {
                                    IconName::HardDrive
                                })
                                .tooltip(if grid_view {
                                    gettext("Grid")
                                } else {
                                    gettext("List")
                                })
                                .accessibility_label(gettext("Toggle container view"))
                                .on_click(move |_, _, cx| on_toggle_view(cx)),
                        )
                        .child(
                            Button::new("toggle-running-first")
                                .when(running_first, |b| b.primary())
                                .when(!running_first, |b| b.ghost())
                                .small()
                                .icon(IconName::Cpu)
                                .tooltip(gettext("Show running containers first"))
                                .accessibility_label(gettext("Toggle running containers first"))
                                .on_click(move |_, _, cx| on_toggle_running_first(cx)),
                        )
                        .child(
                            Button::new("filter-running-containers")
                                .small()
                                .when(only_running, |b| b.primary())
                                .when(!only_running, |b| b.outline())
                                .icon(IconName::CircleCheck)
                                .tooltip(gettext("Show running containers only"))
                                .accessibility_label(gettext("Toggle running only filter"))
                                .on_click(move |_, _, cx| on_toggle_running(cx)),
                        ),
                ),
        )
        .child(if count == 0 {
            empty_state(gettext("No containers found"), muted_fg).into_any_element()
        } else if grid_view {
            render_container_grid(
                view.clone(),
                client.clone(),
                metrics.clone(),
                network_rates.clone(),
                items,
                on_select.clone(),
                border_color,
                muted_fg,
                secondary_bg,
            )
            .into_any_element()
        } else {
            let item_sizes = vec![gpui::size(px(0.0), px(70.0)); count];
            let client_for_list = client.clone();
            v_virtual_list(
                view,
                "containers-vlist",
                item_sizes.into(),
                move |_this, visible_range, _window, _cx| {
                    visible_range
                        .map(|ix| {
                            render_container_row(
                                ix,
                                &items[ix],
                                client_for_list.clone(),
                                on_select.clone(),
                                border_color,
                                muted_fg,
                                secondary_bg,
                            )
                        })
                        .collect()
                },
            )
            .flex_1()
            .into_any_element()
        })
}

fn detail_controls(
    client: Entity<ClientEntity>,
    id: String,
    name: String,
    status: ContainerStatus,
    pending: Option<ResourceAction>,
    has_healthcheck: bool,
    manual_health_check: bool,
) -> AnyElement {
    h_flex()
        .items_center()
        .flex_wrap()
        .justify_end()
        .gap(px(6.0))
        .child(container_detail_actions(
            id,
            name,
            status,
            pending,
            client,
            has_healthcheck,
            manual_health_check,
            action_dialogs(),
        ))
        .into_any_element()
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

fn format_duration_ms(milliseconds: i64) -> String {
    let seconds = milliseconds.max(0) / 1_000;
    format!(
        "{:02}:{:02}:{:02}",
        seconds / 3_600,
        (seconds / 60) % 60,
        seconds % 60
    )
}

fn overview(
    client: Entity<ClientEntity>,
    client_ref: &ClientEntity,
    id: &str,
    stats: Option<&dto::ContainerStats>,
    network_rates: Option<(u64, u64)>,
    top: Option<&dto::Top>,
    border_color: Hsla,
    muted_fg: Hsla,
    on_refresh_monitoring: impl Fn(String, &mut App) + Clone + 'static,
) -> AnyElement {
    let mut overview = v_flex().flex_1().gap(px(16.0));
    let Some(container) = client_ref
        .containers()
        .iter()
        .find(|container| container_summary(container).id == id)
    else {
        return overview.into_any_element();
    };
    let c = container_summary(container);
    let status = ContainerStatus::from(c.status);
    let ports_element: AnyElement = if c.ports.is_empty() {
        div().child(gettext("None")).into_any_element()
    } else {
        v_flex()
            .gap(px(4.0))
            .children(c.ports.iter().enumerate().map(|(ix, p)| {
                let detail = match p.host_port {
                    Some(host) => {
                        format!("{}:{host} → {}/{}", p.host_ip, p.target_port, p.protocol)
                    }
                    None => format!("{}/{}", p.target_port, p.protocol),
                };
                h_flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(div().child(SharedString::from(detail)))
                    .when_some(p.host_port, |row, host| {
                        row.child(port_open_button(ix, host))
                            .child(copy_value_button(
                                ("copy-port", ix),
                                host.to_string(),
                                gettext("Copy port"),
                            ))
                    })
                    .into_any_element()
            }))
            .into_any_element()
    };
    let id_element: AnyElement = h_flex()
        .items_center()
        .gap(px(6.0))
        .child(div().child(SharedString::from(short_id(&c.id).to_owned())))
        .child(copy_value_button(
            "copy-container-id",
            c.id.clone(),
            gettext("Copy container ID"),
        ))
        .into_any_element();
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
        .item(gettext("ID"), id_element, 1)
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
        .item(gettext("Ports"), ports_element, 1);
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
        let mut section = v_flex()
            .gap(px(8.0))
            .p(px(12.0))
            .rounded(px(8.0))
            .border_1()
            .border_color(border_color)
            .child(div().font_semibold().text_sm().child(gettext("Volumes")));
        for (ix, mount) in c.mounts.volumes.iter().enumerate() {
            let container_id = c.id.clone();
            let volume_name = mount.name.clone();
            let destination = mount.params.destination.clone();
            let running = status == ContainerStatus::Running;
            let dialog_client = client.clone();
            let action = icon_action_button(
                ("browse-volume", ix),
                IconName::FolderOpen,
                gettext("Browse volume contents"),
                IconActionTone::Quiet,
            )
            .on_click(move |_, window, cx| {
                container_dialogs::open_volume_browser_dialog(
                    dialog_client.clone(),
                    container_id.clone(),
                    volume_name.clone(),
                    destination.clone(),
                    running,
                    window,
                    cx,
                );
            })
            .into_any_element();
            section = section.child(mount_row(
                mount.name.clone(),
                mount.params.destination.clone(),
                mount.params.rw,
                muted_fg,
                Some(action),
            ));
        }
        for (ix, mount) in c.mounts.binds.iter().enumerate() {
            let params = mount.params();
            let container_id = c.id.clone();
            let bind_source = params.source.clone();
            let destination = params.destination.clone();
            let running = status == ContainerStatus::Running;
            let dialog_client = client.clone();
            let action = icon_action_button(
                ("browse-bind", ix),
                IconName::FolderOpen,
                gettext("Browse volume contents"),
                IconActionTone::Quiet,
            )
            .on_click(move |_, window, cx| {
                container_dialogs::open_volume_browser_dialog(
                    dialog_client.clone(),
                    container_id.clone(),
                    bind_source.clone(),
                    destination.clone(),
                    running,
                    window,
                    cx,
                );
            })
            .into_any_element();
            section = section.child(mount_row(
                params.source.clone(),
                params.destination.clone(),
                params.rw,
                muted_fg,
                Some(action),
            ));
        }
        overview = overview.child(section);
    }

    if status == ContainerStatus::Running {
        let cid = c.id.clone();
        let mut section = v_flex()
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
                            .on_click(move |_, _, cx| on_refresh_monitoring(cid.clone(), cx)),
                    ),
            );
        if let Some(st) = stats {
            section = section.child(resource_stats_section(st, network_rates));
        }
        if let Some(top_data) = top {
            section = section.child(processes_preview(top_data, muted_fg));
        }
        overview = overview.child(section);
    }
    overview.into_any_element()
}

fn copy_value_button(
    id: impl Into<ElementId>,
    value: String,
    label: impl Into<SharedString>,
) -> Button {
    let label = label.into();
    icon_action_button(id, IconName::Copy, label, IconActionTone::Quiet).on_click(
        move |_, _, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(value.clone()));
        },
    )
}

fn port_open_button(ix: usize, host_port: u16) -> Button {
    let url = format!("http://localhost:{host_port}");
    icon_action_button(
        ("open-port", ix),
        IconName::ExternalLink,
        gettext("Open in Browser"),
        IconActionTone::Quiet,
    )
    .on_click(move |_, _, cx| cx.open_url(&url))
}

fn mount_row(
    name: String,
    destination: String,
    rw: bool,
    muted_fg: Hsla,
    action: Option<AnyElement>,
) -> impl IntoElement {
    h_flex()
        .justify_between()
        .gap(px(12.0))
        .text_xs()
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(div().font_medium().child(name))
                .child(div().text_color(muted_fg).child(destination)),
        )
        .child(
            h_flex()
                .items_center()
                .gap(px(6.0))
                .child(div().text_color(muted_fg).child(if rw {
                    gettext("Read/write")
                } else {
                    gettext("Read only")
                }))
                .when_some(action, |row, action| row.child(action)),
        )
}

fn resource_stats_section(
    st: &dto::ContainerStats,
    network_rates: Option<(u64, u64)>,
) -> impl IntoElement {
    let cpu = st.cpu.unwrap_or(0.0).clamp(0.0, 100.0) as f32;
    let mem_perc = st.mem_perc.unwrap_or(0.0).clamp(0.0, 100.0) as f32;
    let mem_text = match (st.mem_usage, st.mem_limit) {
        (Some(u), Some(l)) => format!("{} / {} ({mem_perc:.1}%)", format_bytes(u), format_bytes(l)),
        (Some(u), None) => format_bytes(u),
        _ => format!("{mem_perc:.1}%"),
    };

    v_flex()
        .gap(px(4.0))
        .child(metric_row_with_progress(
            gettext("CPU"),
            format!("{cpu:.1}%"),
            "cpu-progress",
            cpu,
        ))
        .child(metric_row_with_progress(
            gettext("Memory"),
            mem_text,
            "mem-progress",
            mem_perc,
        ))
        .child(metric_row(
            gettext("Network"),
            network_rates
                .map(|(rx, tx)| format!("↓ {}/s  ↑ {}/s", format_bytes(rx), format_bytes(tx)))
                .unwrap_or_else(|| gettext("Waiting for data")),
        ))
        .child(metric_row(
            gettext("Disk I/O"),
            format!(
                "↓ {}  ↑ {}",
                st.block_input
                    .map(format_bytes)
                    .unwrap_or_else(|| "—".into()),
                st.block_output
                    .map(format_bytes)
                    .unwrap_or_else(|| "—".into())
            ),
        ))
}

fn metric_row(label: impl Into<SharedString>, value: impl Into<SharedString>) -> impl IntoElement {
    v_flex().gap(px(4.0)).child(
        h_flex()
            .justify_between()
            .text_xs()
            .child(label.into())
            .child(value.into()),
    )
}

fn metric_row_with_progress(
    label: impl Into<SharedString>,
    value: impl Into<SharedString>,
    id: &'static str,
    progress: f32,
) -> impl IntoElement {
    v_flex()
        .gap(px(4.0))
        .child(
            h_flex()
                .justify_between()
                .text_xs()
                .child(label.into())
                .child(value.into()),
        )
        .child(Progress::new(id).value(progress))
}

fn processes_preview(top: &dto::Top, muted_fg: Hsla) -> impl IntoElement {
    let procs = top.processes();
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
        }))
}

fn process_monitor(
    top: Option<&dto::Top>,
    border_color: Hsla,
    surface: Hsla,
    muted_fg: Hsla,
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
    border_color: Hsla,
    muted_fg: Hsla,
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
        .find(|container| container_summary(container).id == id);
    let summary = found.map(container_summary);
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
    let tabs_spec: Vec<(DetailTab, IconName, SharedString)> = {
        let mut tabs: Vec<(DetailTab, IconName, SharedString)> = vec![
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
    let tabs = detail_tabs(active_tab, tabs_spec.as_slice(), on_switch_tab.clone());
    let controls = detail_controls(
        client.clone(),
        id.to_owned(),
        title.clone(),
        status,
        client_ref.container_pending_action(id),
        has_healthcheck,
        capabilities.manual_health_check,
    );
    let header = detail_header(title, Some(controls), tabs, on_back);
    let body = match active_tab {
        DetailTab::Overview => overview(
            client.clone(),
            client_ref,
            id,
            stats,
            network_rates,
            top,
            theme.border,
            theme.muted_foreground,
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

pub struct LogViewerEntity {
    engine: Engine,
    container_id: String,
    lines: Vec<String>,
    search_input: Entity<InputState>,
    show_timestamps: bool,
    font_scale: f32,
    error: Option<String>,
    _stream_task: Option<gpui::Task<()>>,
    _sub: gpui::Subscription,
}

impl LogViewerEntity {
    pub fn set_show_timestamps(&mut self, show_timestamps: bool, cx: &mut gpui::Context<Self>) {
        if self.show_timestamps != show_timestamps {
            self.show_timestamps = show_timestamps;
            self.restart_stream(cx);
        }
    }

    pub fn new(
        engine: Engine,
        container_id: String,
        show_timestamps: bool,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) -> Self {
        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(gettext("Filter logs...")));
        let sub = cx.observe(&search_input, |_, _, cx| cx.notify());

        let mut entity = Self {
            engine,
            container_id,
            lines: Vec::new(),
            search_input,
            show_timestamps,
            font_scale: 1.0,
            error: None,
            _stream_task: None,
            _sub: sub,
        };
        entity.restart_stream(cx);
        entity
    }

    fn restart_stream(&mut self, cx: &mut gpui::Context<Self>) {
        self.lines.clear();
        self.error = None;
        let engine = self.engine.clone();
        let cid = self.container_id.clone();
        let timestamps = self.show_timestamps;

        let task = cx.spawn(async move |this, cx| {
            let mut stream = Pipe::new(engine.containers(), move |containers| {
                let api = containers.get(cid);
                let opts = LogsOpts {
                    follow: true,
                    stdout: true,
                    stderr: true,
                    timestamps,
                    tail: "500".to_owned(),
                    ..Default::default()
                };
                Box::pin(async_stream::stream! {
                    let mut inner = api.logs(opts);
                    while let Some(item) = inner.next().await {
                        yield item;
                    }
                })
            })
            .stream();

            while let Some(item) = stream.next().await {
                let cont = match item {
                    Ok(chunk) => {
                        let bytes: bytes::Bytes = chunk.into();
                        let text = String::from_utf8_lossy(&bytes).into_owned();
                        this.update(cx, |this, cx| {
                            for line in text.lines() {
                                this.lines.push(line.to_owned());
                            }
                            if this.lines.len() > 5000 {
                                let excess = this.lines.len() - 5000;
                                this.lines.drain(..excess);
                            }
                            cx.notify();
                        })
                        .is_ok()
                    }
                    Err(err) => {
                        let _ = this.update(cx, |this, cx| {
                            this.error = Some(err.to_string());
                            cx.notify();
                        });
                        false
                    }
                };
                if !cont {
                    break;
                }
            }
        });

        self._stream_task = Some(task);
        cx.notify();
    }
}

impl Render for LogViewerEntity {
    fn render(&mut self, _window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let query = self.search_input.read(cx).value().to_lowercase();
        let filtered: Vec<String> = if query.is_empty() {
            self.lines.clone()
        } else {
            self.lines
                .iter()
                .filter(|l| l.to_lowercase().contains(&query))
                .cloned()
                .collect()
        };

        let count = filtered.len();
        let font_px = (13.0 * self.font_scale).clamp(8.0, 28.0);
        let row_h = (font_px * 1.55).ceil();
        let theme = cx.theme();
        let border_color = theme.border;
        let muted_fg = theme.muted_foreground;
        let bg = theme.secondary;

        v_flex()
            .flex_1()
            .size_full()
            .gap(px(8.0))
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .w(px(260.0))
                            .child(Input::new(&self.search_input).small()),
                    )
                    .child(
                        h_flex()
                            .gap(px(6.0))
                            .items_center()
                            .child(
                                Button::new("logs-timestamps")
                                    .xsmall()
                                    .when(self.show_timestamps, |b| b.primary())
                                    .when(!self.show_timestamps, |b| b.outline())
                                    .label(gettext("Timestamps"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.show_timestamps = !this.show_timestamps;
                                        this.restart_stream(cx);
                                    })),
                            )
                            .child(
                                Button::new("logs-zoom-out")
                                    .outline()
                                    .xsmall()
                                    .label("-")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.font_scale = (this.font_scale - 0.1).max(0.6);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted_fg)
                                    .child(SharedString::from(format!(
                                        "{:.0}%",
                                        self.font_scale * 100.0
                                    ))),
                            )
                            .child(
                                Button::new("logs-zoom-in")
                                    .outline()
                                    .xsmall()
                                    .label("+")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.font_scale = (this.font_scale + 0.1).min(2.2);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new("logs-reconnect")
                                    .ghost()
                                    .xsmall()
                                    .label(gettext("Reload"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.restart_stream(cx);
                                    })),
                            ),
                    ),
            )
            .when_some(self.error.as_ref(), |el, err| {
                el.child(
                    div()
                        .text_xs()
                        .text_color(theme.danger)
                        .child(SharedString::from(err.clone())),
                )
            })
            .child(
                div()
                    .h(px(520.0))
                    .min_h(px(320.0))
                    .overflow_y_scrollbar()
                    .p(px(8.0))
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(border_color)
                    .bg(bg)
                    .child(if count == 0 {
                        div()
                            .flex()
                            .size_full()
                            .items_center()
                            .justify_center()
                            .text_xs()
                            .text_color(muted_fg)
                            .child(SharedString::from(gettext("No log lines yet")))
                            .into_any_element()
                    } else {
                        v_flex()
                            .children(filtered.iter().map(|line| {
                                div()
                                    .h(px(row_h))
                                    .font_family("monospace")
                                    .text_size(px(font_px))
                                    .whitespace_nowrap()
                                    .child(SharedString::from(line.clone()))
                            }))
                            .into_any_element()
                    }),
            )
    }
}
