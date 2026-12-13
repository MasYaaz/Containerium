use super::dialogs as pod_dialogs;
use super::*;

pub fn render_pods_panel<V: Render>(
    view: Entity<V>,
    client: Entity<ClientEntity>,
    sort_descending: bool,
    on_toggle_sort_direction: impl Fn(&mut App) + 'static,
    on_select: impl Fn(SelectedItem, &mut App) + Clone + 'static,
    cx: &App,
) -> impl IntoElement {
    let mut items: Vec<dto::PodSummary> = client.read(cx).pods().to_vec();
    items.sort_by(|a, b| {
        let order = a.name.to_lowercase().cmp(&b.name.to_lowercase());
        if sort_descending {
            order.reverse()
        } else {
            order
        }
    });
    let count = items.len();
    let pending_items = items
        .iter()
        .map(|pod| client.read(cx).pod_pending_action(&pod.id))
        .collect::<Vec<_>>();
    let theme = cx.theme();
    let border_color = theme.border;
    let muted_fg = theme.muted_foreground;
    let secondary_bg = theme.secondary;

    page_shell()
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .child(page_title(gettext("Pods")))
                .child(
                    h_flex()
                        .gap(px(8.0))
                        .child(
                            Button::new("sort-pods-direction")
                                .ghost()
                                .small()
                                .icon(if sort_descending {
                                    IconName::ArrowDown
                                } else {
                                    IconName::ArrowUp
                                })
                                .accessibility_label(gettext("Toggle sort direction"))
                                .on_click(move |_, _, cx| on_toggle_sort_direction(cx)),
                        )
                        .child({
                            let c = client.clone();
                            Button::new("toolbar-create-pod")
                                .primary()
                                .small()
                                .icon(IconName::Plus)
                                .tooltip(gettext("Create pod"))
                                .accessibility_label(gettext("Create pod"))
                                .on_click(move |_, window, cx| {
                                    pod_dialogs::open_create_pod_dialog(c.clone(), window, cx);
                                })
                        })
                        .child({
                            let c = client.clone();
                            Button::new("toolbar-prune-pods")
                                .outline()
                                .small()
                                .icon(gpui_kit_assets::IconName::Trash)
                                .tooltip(gettext("Prune stopped pods"))
                                .accessibility_label(gettext("Prune pods"))
                                .on_click(move |_, window, cx| {
                                    let c2 = c.clone();
                                    crate::ui::components::confirm_dialog::open_prune_confirm_dialog(
                                        gettext("Prune Pods"),
                                        gettext("Remove all non-running pods?"),
                                        move |cx| {
                                            c2.update(cx, |cl, cx| cl.prune_pods(cx));
                                        },
                                        window,
                                        cx,
                                    );
                                })
                        }),
                ),
        )
        .child(if count == 0 {
            empty_state(gettext("No pods found"), muted_fg).into_any_element()
        } else {
            let item_sizes = vec![gpui::size(px(0.0), px(70.0)); count];
            let client_for_list = client.clone();

            v_virtual_list(
                view,
                "pods-vlist",
                item_sizes.into(),
                move |_this, visible_range, _window, _cx| {
                    visible_range
                        .map(|ix| {
                            let pod = &items[ix];
                            let status = PodStatus::from(pod.status);
                            let pid = pod.id.clone();
                            let pending = pending_items[ix];
                            let select_id = pid.clone();
                            let select_row = on_select.clone();

                            resource_row(border_color, secondary_bg)
                                .id(("pod-row", ix))
                                .on_click(move |_, _, cx| {
                                    select_row(SelectedItem::Pod(select_id.clone()), cx);
                                })
                                .child(resource_summary(
                                    h_flex()
                                        .gap(px(8.0))
                                        .items_center()
                                        .child(
                                            div()
                                                .font_semibold()
                                                .text_sm()
                                                .child(SharedString::from(pod.name.clone())),
                                        )
                                        .child(status_transition(
                                            pod_status_tag(status),
                                            "pod",
                                            &pid,
                                            &format!("{status:?}"),
                                        )),
                                    short_id(&pid).to_owned(),
                                    muted_fg,
                                ))
                                .child(
                                    resource_actions()
                                        .when(status.can_start(), |row| {
                                            let client = client_for_list.clone();
                                            let id = pid.clone();
                                            row.child(
                                                pending_or_disabled_action_button(
                                                    ("start-p", ix),
                                                    ResourceAction::Start,
                                                    pending,
                                                    compact_icon_action_button(
                                                        ("start-p", ix),
                                                        IconName::Play,
                                                        gettext("Start pod"),
                                                        IconActionTone::Primary,
                                                    )
                                                    .on_click(move |_, _, cx| {
                                                        cx.stop_propagation();
                                                        client.update(cx, |c, cx| {
                                                            c.start_pod(id.clone(), cx);
                                                        });
                                                    }),
                                                )
                                            )
                                        })
                                        .when(status.can_stop(), |row| {
                                            let client = client_for_list.clone();
                                            let id = pid.clone();
                                            row.child(
                                                pending_or_disabled_action_button(
                                                    ("stop-p", ix),
                                                    ResourceAction::Stop,
                                                    pending,
                                                    compact_icon_action_button(
                                                        ("stop-p", ix),
                                                        IconName::Square,
                                                        gettext("Stop pod"),
                                                        IconActionTone::Quiet,
                                                    )
                                                    .on_click(move |_, _, cx| {
                                                        cx.stop_propagation();
                                                        client.update(cx, |c, cx| {
                                                            c.stop_pod(id.clone(), cx);
                                                        });
                                                    }),
                                                )
                                            )
                                        })
                                        .when(pending.is_none() && status.can_restart(), |row| {
                                            let client = client_for_list.clone();
                                            let id = pid.clone();
                                            row.child(
                                                compact_icon_action_button(
                                                    ("restart-p", ix),
                                                    IconName::RefreshCw,
                                                    gettext("Restart pod"),
                                                    IconActionTone::Quiet,
                                                )
                                                .on_click(move |_, _, cx| {
                                                    cx.stop_propagation();
                                                    client.update(cx, |c, cx| {
                                                        c.restart_pod(id.clone(), cx);
                                                    });
                                                }),
                                            )
                                        })
                                        .when(pending.is_none() && status.can_pause(), |row| {
                                            let client = client_for_list.clone();
                                            let id = pid.clone();
                                            row.child(
                                                compact_icon_action_button(
                                                    ("pause-p", ix),
                                                    IconName::Pause,
                                                    gettext("Pause pod"),
                                                    IconActionTone::Quiet,
                                                )
                                                .on_click(move |_, _, cx| {
                                                    cx.stop_propagation();
                                                    client.update(cx, |c, cx| {
                                                        c.pause_pod(id.clone(), cx);
                                                    });
                                                }),
                                            )
                                        })
                                        .when(pending.is_none() && status.can_resume(), |row| {
                                            let client = client_for_list.clone();
                                            let id = pid.clone();
                                            row.child(
                                                compact_icon_action_button(
                                                    ("resume-p", ix),
                                                    IconName::Play,
                                                    gettext("Resume pod"),
                                                    IconActionTone::Primary,
                                                )
                                                .on_click(move |_, _, cx| {
                                                    cx.stop_propagation();
                                                    client.update(cx, |c, cx| {
                                                        c.unpause_pod(id.clone(), cx);
                                                    });
                                                }),
                                            )
                                        })
                                        .when(pending.is_none(), |row| row.child({
                                            let client = client_for_list.clone();
                                            let id = pid.clone();
                                            compact_icon_action_button(
                                                ("del-p", ix),
                                                gpui_kit_assets::IconName::Trash,
                                                gettext("Delete pod"),
                                                IconActionTone::Danger,
                                            )
                                            .on_click(
                                                move |_, _, cx| {
                                                    cx.stop_propagation();
                                                    client.update(cx, |c, cx| {
                                                        c.delete_pod(id.clone(), true, cx);
                                                    });
                                                },
                                            )
                                        }))
                                        .when_some(
                                            pending.filter(|action| {
                                                *action != ResourceAction::Start
                                                    && *action != ResourceAction::Stop
                                            }),
                                            |row, action| {
                                            row.child(pending_action_button(
                                                ("pod-pending-action", ix),
                                                action,
                                            ))
                                        }),
                                )
                        })
                        .collect()
                },
            )
            .flex_1()
            .into_any_element()
        })
}
