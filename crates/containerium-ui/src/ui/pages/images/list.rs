use super::dialogs as image_dialogs;
use super::*;

pub fn render_images_panel<V: Render>(
    view: Entity<V>,
    client: Entity<ClientEntity>,
    sort_by_tag: bool,
    sort_descending: bool,
    on_toggle_sort_attribute: impl Fn(&mut App) + 'static,
    on_toggle_sort_direction: impl Fn(&mut App) + 'static,
    on_search_images: impl Fn(&mut App) + 'static,
    on_select: impl Fn(SelectedItem, &mut App) + Clone + 'static,
    cx: &App,
) -> impl IntoElement {
    let mut items: Vec<dto::ImageSummary> = client
        .read(cx)
        .images()
        .iter()
        .map(|img| dto::ImageSummary {
            created: img.created,
            dangling: img.dangling,
            id: img.id.clone(),
            repo_tags: img.repo_tags.clone(),
            size: img.size,
        })
        .collect();
    items.sort_by(|a, b| {
        let key = |image: &dto::ImageSummary| {
            let mut tags = image.repo_tags.iter().cloned().collect::<Vec<_>>();
            tags.sort();
            let tag = tags
                .first()
                .cloned()
                .unwrap_or_else(|| short_id(&image.id).to_owned());
            if sort_by_tag {
                tag.rsplit_once(':')
                    .map(|(_, tag)| tag.to_owned())
                    .unwrap_or(tag)
            } else {
                tag.rsplit_once(':')
                    .map(|(name, _)| name.to_owned())
                    .unwrap_or(tag)
            }
        };
        let order = key(a).to_lowercase().cmp(&key(b).to_lowercase());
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
                .child(page_title(gettext("Images")))
                .child(
                    h_flex()
                        .gap(px(8.0))
                        .child(
                            Button::new("sort-images-attribute")
                                .outline()
                                .small()
                                .icon(IconName::SortAscending)
                                .tooltip(if sort_by_tag {
                                    gettext("Sort: Tag")
                                } else {
                                    gettext("Sort: Name")
                                })
                                .accessibility_label(gettext("Toggle image sort field"))
                                .on_click(move |_, _, cx| on_toggle_sort_attribute(cx)),
                        )
                        .child(
                            Button::new("sort-images-direction")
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
                            Button::new("toolbar-pull-image")
                                .primary()
                                .small()
                                .icon(IconName::ArrowDown)
                                .tooltip(gettext("Pull image by registry reference"))
                                .accessibility_label(gettext("Pull image"))
                                .on_click(move |_, window, cx| {
                                    image_dialogs::open_pull_image_dialog(c.clone(), window, cx);
                                })
                        })
                        .child(
                            Button::new("toolbar-search-images")
                                .ghost()
                                .small()
                                .icon(IconName::Search)
                                .tooltip(gettext("Search image registries"))
                                .accessibility_label(gettext("Search images"))
                                .on_click(move |_, _, cx| on_search_images(cx)),
                        )
                        .child({
                            let c = client.clone();
                            Button::new("toolbar-build-image")
                                .outline()
                                .small()
                                .icon(IconName::Plus)
                                .tooltip(gettext("Build image"))
                                .accessibility_label(gettext("Build image"))
                                .on_click(move |_, window, cx| {
                                    image_dialogs::open_build_image_dialog(c.clone(), window, cx);
                                })
                        })
                        .child({
                            let c = client.clone();
                            Button::new("toolbar-prune-images")
                                .outline()
                                .small()
                                .icon(gpui_kit_assets::IconName::Trash)
                                .tooltip(gettext("Prune unused images"))
                                .accessibility_label(gettext("Prune images"))
                                .on_click(move |_, window, cx| {
                                    let c2 = c.clone();
                                    crate::ui::components::confirm_dialog::open_prune_confirm_dialog(
                                        gettext("Prune Images"),
                                        gettext("Remove all unused images?"),
                                        move |cx| {
                                            c2.update(cx, |cl, cx| {
                                                cl.prune_images(
                                                    opts::ImagesPruneOpts {
                                                        all: true,
                                                        ..Default::default()
                                                    },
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
            empty_state(gettext("No images found"), muted_fg).into_any_element()
        } else {
            let item_sizes = vec![gpui::size(px(0.0), px(70.0)); count];
            let client_for_list = client.clone();

            v_virtual_list(
                view,
                "images-vlist",
                item_sizes.into(),
                move |_this, visible_range, _window, _cx| {
                    visible_range
                        .map(|ix| {
                            let img = &items[ix];
                            let iid = img.id.clone();
                            let select_id = iid.clone();
                            let select_row = on_select.clone();
                            let title = if img.repo_tags.is_empty() {
                                short_id(&iid).to_owned()
                            } else {
                                img.repo_tags.iter().cloned().collect::<Vec<_>>().join(", ")
                            };

                            resource_row(border_color, secondary_bg)
                                .id(("image-row", ix))
                                .on_click(move |_, _, cx| {
                                    select_row(SelectedItem::Image(select_id.clone()), cx);
                                })
                                .child(resource_summary(
                                    div()
                                        .font_semibold()
                                        .text_sm()
                                        .child(SharedString::from(title)),
                                    format!("{} • {}", format_bytes(img.size), short_id(&iid)),
                                    muted_fg,
                                ))
                                .child(resource_actions().child({
                                    let client = client_for_list.clone();
                                    let id = iid.clone();
                                    compact_icon_action_button(
                                        ("del-i", ix),
                                        gpui_kit_assets::IconName::Trash,
                                        gettext("Delete image"),
                                        IconActionTone::Danger,
                                    )
                                    .on_click(
                                        move |_, _, cx| {
                                            cx.stop_propagation();
                                            client.update(cx, |c, cx| {
                                                c.delete_image(id.clone(), false, cx);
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
