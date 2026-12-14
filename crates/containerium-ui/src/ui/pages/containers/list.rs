use super::dialogs as container_dialogs;
use super::*;

struct ContainerRowItem {
    id: String,
    name: String,
    image: String,
    status: ContainerStatus,
    pod: Option<String>,
    pending: Option<ResourceAction>,
}

fn render_container_grid<V: Render>(
    view: Entity<V>,
    client: Entity<ClientEntity>,
    metrics: HashMap<String, dto::ContainerStats>,
    network_rates: HashMap<String, (u64, u64)>,
    items: Vec<ContainerRowItem>,
    on_select: impl Fn(SelectedItem, &mut App) + Clone + 'static,
    border_color: gpui::Hsla,
    muted_fg: gpui::Hsla,
    secondary_bg: gpui::Hsla,
) -> impl IntoElement {
    let rows = items.len().div_ceil(2);
    let sizes = vec![gpui::size(px(0.0), px(242.0)); rows];
    v_virtual_list(
        view,
        "containers-grid",
        sizes.into(),
        move |_this, visible, _window, _cx| {
            visible
                .map(|row_ix| {
                    let tile = |ix: usize| {
                        let item = &items[ix];
                        let id = item.id.clone();
                        let name = item.name.clone();
                        let image = item.image.clone();
                        let image_label = image.rsplit('/').next().unwrap_or(&image).to_owned();
                        let status = item.status;
                        let pending = item.pending;
                        let pod = item.pod.clone();
                        // Stats are cached independently from the container list and
                        // can outlive a stop operation. Never show those stale values
                        // for a container whose latest engine state is not running.
                        let show_live_stats =
                            status == ContainerStatus::Running && pending.is_none();
                        let stats = show_live_stats
                            .then(|| metrics.get(&id).cloned())
                            .flatten();
                        let rates = show_live_stats
                            .then(|| network_rates.get(&id).copied())
                            .flatten();
                        let select = on_select.clone();
                        let select_id = id.clone();
                        let client = client.clone();
                        let rename_client = client.clone();
                        let rename_id = id.clone();
                        let rename_name = name.clone();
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
                                            .child(
                                                Button::new(("edit-grid-container", ix))
                                                    .ghost()
                                                    .xsmall()
                                                    .icon(IconName::Settings2)
                                                    .tooltip(gettext("Rename container"))
                                                    .accessibility_label(gettext(
                                                        "Rename container",
                                                    ))
                                                    .on_click(move |_, window, cx| {
                                                        cx.stop_propagation();
                                                        container_dialogs::open_rename_container_dialog(
                                                            rename_client.clone(),
                                                            rename_id.clone(),
                                                            rename_name.clone(),
                                                            window,
                                                            cx,
                                                        );
                                                    }),
                                            ),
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
                                    .child({
                                        if pending.is_some() {
                                            // Keep the loading indicator visible, but hide
                                            // resource values until the action completes.
                                            div().into_any_element()
                                        } else if status != ContainerStatus::Running {
                                            if stats.is_none() {
                                                v_flex()
                                                    .justify_center()
                                                    .text_xs()
                                                    .text_color(muted_fg)
                                                    .child(gettext(
                                                        "Statistik resource tersedia saat container menyala",
                                                    ))
                                                    .into_any_element()
                                            } else {
                                                div().into_any_element()
                                            }
                                        } else {
                                    let cpu = stats
                                        .as_ref()
                                        .and_then(|s| s.cpu)
                                        .unwrap_or(0.0)
                                        .clamp(0.0, 100.0)
                                        as f32;
                                    let cpu_label = stats
                                        .as_ref()
                                        .and_then(|s| s.cpu)
                                        .map(|v| format!("{v:.1}%"))
                                        .unwrap_or_else(|| "—".to_owned());
                                    let mem = stats
                                        .as_ref()
                                        .and_then(|s| s.mem_perc)
                                        .unwrap_or(0.0)
                                        .clamp(0.0, 100.0)
                                        as f32;
                                    let mem_label = match stats.as_ref() {
                                        Some(s) => match (s.mem_usage, s.mem_limit) {
                                            (Some(u), Some(l)) => {
                                                format!("{} / {}", format_bytes(u), format_bytes(l))
                                            }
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
                                                .child(
                                                    Progress::new(("container-cpu", ix)).value(cpu),
                                                ),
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
                                                .child(
                                                    Progress::new(("container-memory", ix))
                                                        .value(mem),
                                                ),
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
                                    })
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
                                        h_flex()
                                            .gap(px(4.0))
                                            .when(status.can_start(), |row| {
                                                let c = client.clone();
                                                let action_id = id.clone();
                                                row.child(
                                                    pending_or_disabled_action_button(
                                                        ("grid-container-start", ix),
                                                        ResourceAction::Start,
                                                        pending,
                                                        Button::new(("grid-container-start", ix))
                                                        .primary()
                                                        .xsmall()
                                                        .icon(IconName::Play)
                                                        .tooltip(gettext("Start container"))
                                                        .accessibility_label(gettext(
                                                            "Start container",
                                                        ))
                                                        .on_click(move |_, _, cx| {
                                                            cx.stop_propagation();
                                                            c.update(cx, |c, cx| {
                                                                c.start_container(
                                                                    action_id.clone(),
                                                                    cx,
                                                                )
                                                            })
                                                        }),
                                                    )
                                                )
                                            })
                                            .when(status.can_restart(), |row| {
                                                let c = client.clone();
                                                let action_id = id.clone();
                                                row.child(
                                                    pending_or_disabled_action_button(
                                                        ("grid-container-restart", ix),
                                                        ResourceAction::Restart,
                                                        pending,
                                                        Button::new(("grid-container-restart", ix))
                                                        .ghost()
                                                        .xsmall()
                                                        .icon(IconName::RefreshCw)
                                                        .tooltip(gettext("Restart container"))
                                                        .accessibility_label(gettext(
                                                            "Restart container",
                                                        ))
                                                        .on_click(move |_, _, cx| {
                                                            cx.stop_propagation();
                                                            c.update(cx, |c, cx| {
                                                                c.restart_container(
                                                                    action_id.clone(),
                                                                    cx,
                                                                )
                                                            })
                                                        }),
                                                    )
                                                )
                                            })
                                            .when(status.can_stop(), |row| {
                                                let c = client.clone();
                                                let action_id = id.clone();
                                                row.child(
                                                    pending_or_disabled_action_button(
                                                        ("grid-container-stop", ix),
                                                        ResourceAction::Stop,
                                                        pending,
                                                        Button::new(("grid-container-stop", ix))
                                                        .ghost()
                                                        .xsmall()
                                                        .icon(IconName::Square)
                                                        .tooltip(gettext("Stop container"))
                                                        .accessibility_label(gettext(
                                                            "Stop container",
                                                        ))
                                                        .on_click(move |_, _, cx| {
                                                            cx.stop_propagation();
                                                            c.update(cx, |c, cx| {
                                                                c.stop_container(
                                                                    action_id.clone(),
                                                                    cx,
                                                                )
                                                            })
                                                        }),
                                                    )
                                                )
                                            })
                                            .when(status.can_pause(), |row| {
                                                let c = client.clone();
                                                let action_id = id.clone();
                                                row.child(
                                                    pending_or_disabled_action_button(
                                                        ("grid-container-pause", ix),
                                                        ResourceAction::Pause,
                                                        pending,
                                                        Button::new(("grid-container-pause", ix))
                                                        .ghost()
                                                        .xsmall()
                                                        .icon(IconName::Pause)
                                                        .tooltip(gettext("Pause container"))
                                                        .accessibility_label(gettext(
                                                            "Pause container",
                                                        ))
                                                        .on_click(move |_, _, cx| {
                                                            cx.stop_propagation();
                                                            c.update(cx, |c, cx| {
                                                                c.pause_container(
                                                                    action_id.clone(),
                                                                    cx,
                                                                )
                                                            })
                                                        }),
                                                    )
                                                )
                                            })
                                            .when(status.can_resume(), |row| {
                                                let c = client.clone();
                                                let action_id = id.clone();
                                                row.child(
                                                    pending_or_disabled_action_button(
                                                        ("grid-container-resume", ix),
                                                        ResourceAction::Resume,
                                                        pending,
                                                        Button::new(("grid-container-resume", ix))
                                                        .ghost()
                                                        .xsmall()
                                                        .icon(IconName::Play)
                                                        .tooltip(gettext("Resume container"))
                                                        .accessibility_label(gettext(
                                                            "Resume container",
                                                        ))
                                                        .on_click(move |_, _, cx| {
                                                            cx.stop_propagation();
                                                            c.update(cx, |c, cx| {
                                                                c.unpause_container(
                                                                    action_id.clone(),
                                                                    cx,
                                                                )
                                                            })
                                                        }),
                                                    )
                                                )
                                            })
                                            .when(status.can_force_delete(), |row| {
                                                let c = client.clone();
                                                let action_id = id.clone();
                                                let delete_name = name.clone();
                                                row.child(
                                                    Button::new(("grid-container-delete", ix))
                                                        .ghost()
                                                        .xsmall()
                                                        .disabled(pending.is_some())
                                                        .icon(gpui_kit_assets::IconName::Trash)
                                                        .tooltip(gettext("Delete container"))
                                                        .accessibility_label(gettext(
                                                            "Delete container",
                                                        ))
                                                        .on_click(move |_, window, cx| {
                                                            cx.stop_propagation();
                                                            let c2 = c.clone();
                                                            let id = action_id.clone();
                                                            crate::ui::components::confirm_dialog::open_confirm_dialog(
                                                                gettext("Delete Container"),
                                                                format!(
                                                                    "{} {delete_name}?",
                                                                    gettext("Delete")
                                                                ),
                                                                gettext("Delete"),
                                                                move |cx| {
                                                                    c2.update(cx, |c, cx| {
                                                                        c.delete_container(
                                                                            id.clone(),
                                                                            true,
                                                                            cx,
                                                                        )
                                                                    })
                                                                },
                                                                window,
                                                                cx,
                                                            );
                                                        }),
                                                )
                                            })
                                            ,
                                    ),
                            )
                    };
                    let first = tile(row_ix * 2);
                    h_flex()
                        .w_full()
                        .gap(px(8.0))
                        .child(first)
                        .when(row_ix * 2 + 1 < items.len(), |row| {
                            row.child(tile(row_ix * 2 + 1))
                        })
                })
                .collect()
        },
    )
    .flex_1()
    .max_w(px(620.0))
    .self_center()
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
        .map(container_summary)
        .filter(|container| !container.is_infra)
        .filter(|c| {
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
        .map(|c| ContainerRowItem {
            id: c.id.clone(),
            name: c.name.clone(),
            image: c
                .image_name
                .clone()
                .unwrap_or_else(|| short_id(&c.image_id).to_owned()),
            status: ContainerStatus::from(c.status),
            pod: c.pod_id.as_ref().and_then(|id| pod_names.get(id).cloned()),
            pending: client_ref.container_pending_action(&c.id),
        })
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
                                            crate::ui::components::confirm_dialog::open_prune_confirm_dialog(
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
        } else {
            if grid_view {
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
                                let c = &items[ix];
                                let status = c.status;
                                let pending = c.pending;
                                let cid = c.id.clone();
                                let name = c.name.clone();
                                let image = c.image.clone();
                                let select_row = on_select.clone();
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
                                        resource_actions()
                                            .when(status.can_start(), |row| {
                                                let client = client_for_list.clone();
                                                let id = cid.clone();
                                                row.child(
                                                    pending_or_disabled_action_button(
                                                        ("start-c", ix),
                                                        ResourceAction::Start,
                                                        pending,
                                                        compact_icon_action_button(
                                                            ("start-c", ix),
                                                            IconName::Play,
                                                            gettext("Start container"),
                                                            IconActionTone::Primary,
                                                        )
                                                        .on_click(move |_, _, cx| {
                                                            cx.stop_propagation();
                                                            client.update(cx, |c, cx| {
                                                                c.start_container(id.clone(), cx);
                                                            });
                                                        }),
                                                    )
                                                )
                                            })
                                            .when(status.can_stop(), |row| {
                                                let client = client_for_list.clone();
                                                let id = cid.clone();
                                                row.child(
                                                    pending_or_disabled_action_button(
                                                        ("stop-c", ix),
                                                        ResourceAction::Stop,
                                                        pending,
                                                        compact_icon_action_button(
                                                            ("stop-c", ix),
                                                            IconName::Square,
                                                            gettext("Stop container"),
                                                            IconActionTone::Quiet,
                                                        )
                                                        .on_click(move |_, _, cx| {
                                                            cx.stop_propagation();
                                                            client.update(cx, |c, cx| {
                                                                c.stop_container(id.clone(), cx);
                                                            });
                                                        }),
                                                    )
                                                )
                                            })
                                            .when(pending.is_none() && status.can_restart(), |row| {
                                                let client = client_for_list.clone();
                                                let id = cid.clone();
                                                row.child(
                                                    compact_icon_action_button(
                                                        ("restart-c", ix),
                                                        IconName::RefreshCw,
                                                        gettext("Restart container"),
                                                        IconActionTone::Quiet,
                                                    )
                                                    .on_click(move |_, _, cx| {
                                                        cx.stop_propagation();
                                                        client.update(cx, |c, cx| {
                                                            c.restart_container(id.clone(), cx);
                                                        });
                                                    }),
                                                )
                                            })
                                            .when(pending.is_none() && status.can_pause(), |row| {
                                                let client = client_for_list.clone();
                                                let id = cid.clone();
                                                row.child(
                                                    compact_icon_action_button(
                                                        ("pause-c", ix),
                                                        IconName::Pause,
                                                        gettext("Pause container"),
                                                        IconActionTone::Quiet,
                                                    )
                                                    .on_click(move |_, _, cx| {
                                                        cx.stop_propagation();
                                                        client.update(cx, |c, cx| {
                                                            c.pause_container(id.clone(), cx);
                                                        });
                                                    }),
                                                )
                                            })
                                            .when(pending.is_none() && status.can_resume(), |row| {
                                                let client = client_for_list.clone();
                                                let id = cid.clone();
                                                row.child(
                                                    compact_icon_action_button(
                                                        ("resume-c", ix),
                                                        IconName::Play,
                                                        gettext("Resume container"),
                                                        IconActionTone::Primary,
                                                    )
                                                    .on_click(move |_, _, cx| {
                                                        cx.stop_propagation();
                                                        client.update(cx, |c, cx| {
                                                            c.unpause_container(id.clone(), cx);
                                                        });
                                                    }),
                                                )
                                            })
                                            .when(pending.is_none() && status.can_force_delete(), |row| {
                                                let client = client_for_list.clone();
                                                let id = cid.clone();
                                                row.child(
                                                    compact_icon_action_button(
                                                        ("del-c", ix),
                                                        gpui_kit_assets::IconName::Trash,
                                                        gettext("Delete container"),
                                                        IconActionTone::Danger,
                                                    )
                                                    .on_click(move |_, _, cx| {
                                                        cx.stop_propagation();
                                                        client.update(cx, |c, cx| {
                                                            c.delete_container(
                                                                id.clone(),
                                                                true,
                                                                cx,
                                                            );
                                                        });
                                                    }),
                                                )
                                            }),
                                    )
                            })
                            .collect()
                    },
                )
                .flex_1()
                .into_any_element()
            }
        })
}
