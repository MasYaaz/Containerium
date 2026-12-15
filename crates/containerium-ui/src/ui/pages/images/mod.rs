use containerium_core::i18n::gettext;
use containerium_engine::dto;
use containerium_engine::opts;
use gpui::AnyElement;
use gpui::App;
use gpui::Entity;
use gpui::IntoElement;
use gpui::ParentElement;
use gpui::Render;
use gpui::SharedString;
use gpui::StatefulInteractiveElement;
use gpui::Styled;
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
use gpui_component::v_flex;
use gpui_component::v_virtual_list;

use crate::state::ClientEntity;
use crate::ui::components::confirm_dialog::open_prune_confirm_dialog;
use crate::ui::components::{
    DetailTab, ImageActionDialogs, detail_header, detail_page, detail_tabs, empty_state,
    image_delete_button, image_secondary_actions, page_shell, page_title, property_table,
    resource_actions, resource_row, resource_summary,
};
use crate::ui::pages::inspect::InspectViewerEntity;
use crate::ui::pages::{SelectedItem, format_bytes, short_id};

mod dialogs;

use dialogs as image_dialogs;

fn image_action_dialogs() -> ImageActionDialogs {
    ImageActionDialogs {
        tag: image_dialogs::open_image_tag_dialog,
        untag: image_dialogs::open_image_untag_dialog,
        push: image_dialogs::open_push_image_dialog,
    }
}

fn image_sort_key(image: &dto::ImageSummary, sort_by_tag: bool) -> String {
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
}

fn image_title(image: &dto::ImageSummary) -> String {
    if image.repo_tags.is_empty() {
        short_id(&image.id).to_owned()
    } else {
        image
            .repo_tags
            .iter()
            .cloned()
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn render_image_row(
    ix: usize,
    image: &dto::ImageSummary,
    client: Entity<ClientEntity>,
    on_select: impl Fn(SelectedItem, &mut App) + Clone + 'static,
    border_color: gpui::Hsla,
    muted_fg: gpui::Hsla,
    secondary_bg: gpui::Hsla,
) -> AnyElement {
    let select_id = image.id.clone();
    let title = image_title(image);
    let detail = format!("{} • {}", format_bytes(image.size), short_id(&image.id));
    resource_row(border_color, secondary_bg)
        .id(("image-row", ix))
        .on_click(move |_, _, cx| {
            on_select(SelectedItem::Image(select_id.clone()), cx);
        })
        .child(resource_summary(
            div()
                .font_semibold()
                .text_sm()
                .child(SharedString::from(title)),
            detail,
            muted_fg,
        ))
        .child(resource_actions().child(image_delete_button(
            ("del-i", ix),
            image.id.clone(),
            client,
        )))
        .into_any_element()
}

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
        let order = image_sort_key(a, sort_by_tag)
            .to_lowercase()
            .cmp(&image_sort_key(b, sort_by_tag).to_lowercase());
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
                                    open_prune_confirm_dialog(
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
                            render_image_row(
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

fn overview(client_ref: &ClientEntity, id: &str) -> AnyElement {
    let mut overview = v_flex().flex_1().gap(px(16.0));
    if let Some(img) = client_ref.images().iter().find(|img| img.id == id) {
        let tags = if img.repo_tags.is_empty() {
            gettext("<none>")
        } else {
            img.repo_tags.iter().cloned().collect::<Vec<_>>().join(", ")
        };
        let list = property_table()
            .item(gettext("ID"), img.id.clone(), 1)
            .item(gettext("Tags"), tags, 1)
            .item(gettext("Size"), format_bytes(img.size), 1);
        overview = overview.child(list);
    }
    overview.into_any_element()
}

fn history_entry_row(
    entry: &dto::ImageHistoryEntry,
    border: gpui::Hsla,
    muted_fg: gpui::Hsla,
    surface: gpui::Hsla,
) -> impl IntoElement {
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
        .border_color(border)
        .bg(surface)
        .child(
            v_flex()
                .gap(px(2.0))
                .child(
                    div()
                        .text_sm()
                        .font_semibold()
                        .child(SharedString::from(title)),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(muted_fg)
                        .child(SharedString::from(
                            entry.created_by.clone().unwrap_or_default(),
                        )),
                ),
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
}

pub(crate) fn render_detail(
    client: Entity<ClientEntity>,
    id: &str,
    active_tab: DetailTab,
    inspect_viewer: Option<&Entity<InspectViewerEntity>>,
    on_back: impl Fn(&mut App) + 'static,
    on_switch_tab: impl Fn(DetailTab, &mut gpui::Window, &mut App) + Clone + 'static,
    cx: &App,
) -> impl IntoElement {
    let client_ref = client.read(cx);
    let title = short_id(id).to_owned();
    let theme = cx.theme();
    let tabs_spec = [
        (
            DetailTab::Overview,
            IconName::LayoutDashboard,
            gettext("Overview").into(),
        ),
        (
            DetailTab::Inspect,
            IconName::Inspector,
            gettext("Inspect").into(),
        ),
        (
            DetailTab::History,
            IconName::RotateCw,
            gettext("History").into(),
        ),
    ];
    let tabs = detail_tabs(active_tab, &tabs_spec, on_switch_tab);
    let actions = image_secondary_actions(id.to_owned(), client.clone(), image_action_dialogs())
        .into_any_element();
    let header = detail_header(title, Some(actions), tabs, on_back);
    let body = match active_tab {
        DetailTab::Overview => overview(client_ref, id),
        DetailTab::Inspect => inspect_viewer
            .map(|viewer| viewer.clone().into_any_element())
            .unwrap_or_else(|| div().into_any_element()),
        DetailTab::History => {
            let entries = client_ref.image_history();
            v_flex()
                .flex_1()
                .gap(px(8.0))
                .children(entries.iter().map(|entry| {
                    history_entry_row(entry, theme.border, theme.muted_foreground, theme.secondary)
                }))
                .into_any_element()
        }
        _ => div().into_any_element(),
    };
    detail_page(header, body)
}
