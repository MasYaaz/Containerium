use containerium_core::i18n::gettext;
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
    DetailTab, detail_header, detail_page, detail_tabs, empty_state, page_shell, page_title,
    property_table, resource_actions, resource_row, resource_summary, volume_delete_button,
    volume_secondary_actions,
};
use crate::ui::pages::SelectedItem;
use crate::ui::pages::inspect::InspectViewerEntity;

mod dialogs;

use dialogs as volume_dialogs;

struct VolumeRowItem {
    name: String,
    driver: String,
    mountpoint: String,
    created_at: i64,
}

fn create_button(client: Entity<ClientEntity>) -> impl IntoElement {
    Button::new("toolbar-create-volume")
        .primary()
        .small()
        .icon(IconName::Plus)
        .tooltip(gettext("Create volume"))
        .accessibility_label(gettext("Create volume"))
        .on_click(move |_, window, cx| {
            volume_dialogs::open_create_volume_dialog(client.clone(), window, cx);
        })
}

fn prune_button(client: Entity<ClientEntity>) -> impl IntoElement {
    Button::new("toolbar-prune-volumes")
        .outline()
        .small()
        .icon(gpui_kit_assets::IconName::Trash)
        .tooltip(gettext("Prune unused volumes"))
        .accessibility_label(gettext("Prune volumes"))
        .on_click(move |_, window, cx| {
            let client = client.clone();
            open_prune_confirm_dialog(
                gettext("Prune Volumes"),
                gettext("Remove all unused volumes?"),
                move |cx| {
                    client.update(cx, |client, cx| {
                        client.prune_volumes(opts::VolumesPruneOpts::default(), cx);
                    });
                },
                window,
                cx,
            );
        })
}

fn render_volume_row(
    ix: usize,
    volume: &VolumeRowItem,
    client: Entity<ClientEntity>,
    on_select: impl Fn(SelectedItem, &mut App) + Clone + 'static,
    border_color: gpui::Hsla,
    muted_fg: gpui::Hsla,
    secondary_bg: gpui::Hsla,
) -> AnyElement {
    let select_id = volume.name.clone();
    resource_row(border_color, secondary_bg)
        .id(("volume-row", ix))
        .on_click(move |_, _, cx| {
            on_select(SelectedItem::Volume(select_id.clone()), cx);
        })
        .child(resource_summary(
            div()
                .font_semibold()
                .text_sm()
                .child(SharedString::from(volume.name.clone())),
            format!("{} • {}", volume.driver, volume.mountpoint),
            muted_fg,
        ))
        .child(resource_actions().child(volume_delete_button(
            ("del-v", ix),
            volume.name.clone(),
            client,
        )))
        .into_any_element()
}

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
    let mut items: Vec<VolumeRowItem> = client
        .read(cx)
        .volumes()
        .iter()
        .map(|v| VolumeRowItem {
            name: v.name.clone(),
            driver: v.driver.clone(),
            mountpoint: v.mountpoint.clone(),
            created_at: v.created_at,
        })
        .collect();
    items.sort_by(|a, b| {
        let order = if sort_by_age {
            a.created_at.cmp(&b.created_at)
        } else {
            a.name.to_lowercase().cmp(&b.name.to_lowercase())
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
                .w_full()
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
                        .child(create_button(client.clone()))
                        .child(prune_button(client.clone())),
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
                            render_volume_row(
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

fn overview(client_ref: &ClientEntity, name: &str) -> AnyElement {
    let mut overview = v_flex().flex_1().gap(px(16.0));
    if let Some(vol) = client_ref.volumes().iter().find(|v| v.name == name) {
        let list = property_table()
            .item(gettext("Name"), vol.name.clone(), 1)
            .item(gettext("Driver"), vol.driver.clone(), 1)
            .item(gettext("Mountpoint"), vol.mountpoint.clone(), 1);
        overview = overview.child(list);
    }
    overview.into_any_element()
}

pub(crate) fn render_detail(
    client: Entity<ClientEntity>,
    name: &str,
    active_tab: DetailTab,
    inspect_viewer: Option<&Entity<InspectViewerEntity>>,
    on_back: impl Fn(&mut App) + 'static,
    on_switch_tab: impl Fn(DetailTab, &mut gpui::Window, &mut App) + Clone + 'static,
    cx: &App,
) -> impl IntoElement {
    let client_ref = client.read(cx);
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
    ];
    let tabs = detail_tabs(active_tab, &tabs_spec, on_switch_tab);
    let controls = volume_secondary_actions(name.to_owned(), client.clone()).into_any_element();
    let header = detail_header(name.to_owned(), Some(controls), tabs, on_back);
    let body = match active_tab {
        DetailTab::Overview => overview(client_ref, name),
        DetailTab::Inspect => inspect_viewer
            .map(|viewer| viewer.clone().into_any_element())
            .unwrap_or_else(|| div().into_any_element()),
        _ => div().into_any_element(),
    };
    detail_page(header, body)
}
