use super::*;
use crate::ui::dialogs;

pub fn render_volumes_panel<V: Render>(
    view: Entity<V>,
    client: Entity<ClientEntity>,
    sort_by_age: bool,
    sort_descending: bool,
    on_toggle_sort_attribute: impl Fn(&mut App) + 'static,
    on_toggle_sort_direction: impl Fn(&mut App) + 'static,
    on_select: impl Fn(SelectedItem, &mut App) + Clone + 'static,
    cx: &App,
) -> impl IntoElement {
    let mut items: Vec<(String, String, String, i64)> = client
        .read(cx)
        .volumes()
        .iter()
        .map(|v| {
            (
                v.name.clone(),
                v.driver.clone(),
                v.mountpoint.clone(),
                v.created_at,
            )
        })
        .collect();
    items.sort_by(|a, b| {
        let order = if sort_by_age {
            a.3.cmp(&b.3)
        } else {
            a.0.to_lowercase().cmp(&b.0.to_lowercase())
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
            h_flex()
                .justify_between()
                .items_center()
                .child(page_title(gettext("Volumes")))
                .child(
                    h_flex()
                        .gap(px(8.0))
                        .child(
                            Button::new("sort-volumes-attribute")
                                .outline()
                                .small()
                                .icon(IconName::SortAscending)
                                .tooltip(if sort_by_age {
                                    gettext("Sort: Age")
                                } else {
                                    gettext("Sort: Name")
                                })
                                .accessibility_label(gettext("Toggle volume sort field"))
                                .on_click(move |_, _, cx| on_toggle_sort_attribute(cx)),
                        )
                        .child(
                            Button::new("sort-volumes-direction")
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
                        .child({
                            let c = client.clone();
                            Button::new("toolbar-create-volume")
                                .primary()
                                .small()
                                .icon(IconName::Plus)
                                .tooltip(gettext("Create volume"))
                                .accessibility_label(gettext("Create volume"))
                                .on_click(move |_, window, cx| {
                                    dialogs::open_create_volume_dialog(c.clone(), window, cx);
                                })
                        })
                        .child({
                            let c = client.clone();
                            Button::new("toolbar-prune-volumes")
                                .outline()
                                .small()
                                .icon(gpui_kit_assets::IconName::Trash)
                                .tooltip(gettext("Prune unused volumes"))
                                .accessibility_label(gettext("Prune volumes"))
                                .on_click(move |_, window, cx| {
                                    let c2 = c.clone();
                                    crate::ui::components::confirm_dialog::open_prune_confirm_dialog(
                                        gettext("Prune Volumes"),
                                        gettext("Remove all unused volumes?"),
                                        move |cx| {
                                            c2.update(cx, |cl, cx| {
                                                cl.prune_volumes(
                                                    opts::VolumesPruneOpts::default(),
                                                    cx,
                                                );
                                            });
                                        },
                                        window,
                                        cx,
                                    );
                                })
                        }),
                ),
        )
        .child(if count == 0 {
            empty_state(gettext("No volumes found"), muted_fg).into_any_element()
        } else {
            let item_sizes = vec![gpui::size(px(0.0), px(70.0)); count];
            let client_for_list = client.clone();

            v_virtual_list(
                view,
                "volumes-vlist",
                item_sizes.into(),
                move |_this, visible_range, _window, _cx| {
                    visible_range
                        .map(|ix| {
                            let (name, driver, mountpoint, _created_at) = &items[ix];
                            let vname = name.clone();
                            let select_id = vname.clone();
                            let select_row = on_select.clone();

                            resource_row(border_color, secondary_bg)
                                .id(("volume-row", ix))
                                .on_click(move |_, _, cx| {
                                    select_row(SelectedItem::Volume(select_id.clone()), cx);
                                })
                                .child(resource_summary(
                                    div()
                                        .font_semibold()
                                        .text_sm()
                                        .child(SharedString::from(name.clone())),
                                    format!("{driver} • {mountpoint}"),
                                    muted_fg,
                                ))
                                .child(resource_actions().child({
                                    let client = client_for_list.clone();
                                    let name = vname.clone();
                                    compact_icon_action_button(
                                        ("del-v", ix),
                                        gpui_kit_assets::IconName::Trash,
                                        gettext("Delete volume"),
                                        IconActionTone::Danger,
                                    )
                                    .on_click(
                                        move |_, _, cx| {
                                            cx.stop_propagation();
                                            client.update(cx, |c, cx| {
                                                c.delete_volume(name.clone(), false, cx);
                                            });
                                        },
                                    )
                                }))
                        })
                        .collect()
                },
            )
            .flex_1()
            .into_any_element()
        })
}
