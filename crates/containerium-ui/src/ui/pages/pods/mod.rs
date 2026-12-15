use containerium_core::domain::PodStatus;
use containerium_core::i18n::gettext;
use containerium_engine::dto;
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
use crate::state::ResourceAction;
use crate::ui::components::confirm_dialog::open_prune_confirm_dialog;
use crate::ui::components::status_badge::{StatusBadge, StatusBadgeTone, status_badge};
use crate::ui::components::{
    DetailTab, PodActionButtons, detail_header, detail_page, detail_tabs, empty_state, page_shell,
    page_title, pod_secondary_actions, property_table, resource_actions, resource_row,
    resource_summary, status_transition,
};
use crate::ui::pages::inspect::InspectViewerEntity;
use crate::ui::pages::{SelectedItem, short_id};

mod dialogs;

use dialogs as pod_dialogs;

pub(in crate::ui::pages) fn pod_status_tag(status: PodStatus) -> StatusBadge {
    let tone = match status {
        PodStatus::Running => StatusBadgeTone::Success,
        PodStatus::Paused | PodStatus::Degraded => StatusBadgeTone::Warning,
        PodStatus::Dead | PodStatus::Error | PodStatus::Exited => StatusBadgeTone::Danger,
        _ if status.is_transition() => StatusBadgeTone::Info,
        _ => StatusBadgeTone::Neutral,
    };
    status_badge(status.to_string(), tone)
}

struct PodRowItem {
    id: String,
    name: String,
    status: PodStatus,
    pending: Option<ResourceAction>,
}

fn render_pod_row(
    ix: usize,
    pod: &PodRowItem,
    client: Entity<ClientEntity>,
    on_select: impl Fn(SelectedItem, &mut App) + Clone + 'static,
    border_color: gpui::Hsla,
    muted_fg: gpui::Hsla,
    secondary_bg: gpui::Hsla,
) -> AnyElement {
    let pid = pod.id.clone();
    let status = pod.status;
    let select_id = pid.clone();
    resource_row(border_color, secondary_bg)
        .id(("pod-row", ix))
        .on_click(move |_, _, cx| {
            on_select(SelectedItem::Pod(select_id.clone()), cx);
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
        .child(resource_actions().child(PodActionButtons::new(
            ix,
            pid.clone(),
            status,
            pod.pending,
            client,
        )))
        .into_any_element()
}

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
    let rows: Vec<PodRowItem> = items
        .into_iter()
        .zip(pending_items)
        .map(|(pod, pending)| PodRowItem {
            id: pod.id,
            name: pod.name,
            status: PodStatus::from(pod.status),
            pending,
        })
        .collect();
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
                                    open_prune_confirm_dialog(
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
                            render_pod_row(
                                ix,
                                &rows[ix],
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
    if let Some(p) = client_ref.pods().iter().find(|p| p.id == id) {
        let status = PodStatus::from(p.status);
        let list = property_table()
            .item(gettext("ID"), p.id.clone(), 1)
            .item(gettext("Name"), p.name.clone(), 1)
            .item(
                gettext("Status"),
                pod_status_tag(status).into_any_element(),
                1,
            );
        overview = overview.child(list);
    }
    overview.into_any_element()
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
    let pod = client_ref.pods().iter().find(|pod| pod.id == id);
    let title = pod
        .map(|pod| pod.name.clone())
        .unwrap_or_else(|| id.to_owned());
    let capabilities = client_ref.capabilities().clone();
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
    let actions = capabilities
        .kube_generation
        .then(|| pod_secondary_actions(id.to_owned(), client.clone()))
        .map(IntoElement::into_any_element);
    let header = detail_header(title, actions, tabs, on_back);
    let body = match active_tab {
        DetailTab::Overview => overview(client_ref, id),
        DetailTab::Inspect => inspect_viewer
            .map(|viewer| viewer.clone().into_any_element())
            .unwrap_or_else(|| div().into_any_element()),
        _ => div().into_any_element(),
    };
    detail_page(header, body)
}
