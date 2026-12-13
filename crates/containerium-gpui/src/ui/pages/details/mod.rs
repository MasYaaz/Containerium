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
use gpui_component::StyledExt;
use gpui_component::h_flex;
use gpui_component::scroll::ScrollableElement;
use gpui_component::v_flex;
use pods_core::domain::ContainerStatus;
use pods_core::i18n::gettext;
use pods_engine::dto;

use crate::state::ClientEntity;

use super::SelectedItem;
use super::container_summary;
use super::format_bytes;
use super::short_id;
use crate::ui::components::terminal_view::TerminalEntity;
use crate::ui::components::{back_button, page_shell, toolbar_button};
use crate::ui::pages::containers::logs::LogViewerEntity;
use crate::ui::pages::inspect::InspectViewerEntity;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailsTab {
    Overview,
    Logs,
    Terminal,
    History,
    Inspect,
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
        DetailsTab::Overview => match selected {
            SelectedItem::Container(id) => super::containers::details::overview(
                &client_ref,
                id,
                stats,
                network_rates,
                top,
                border_color,
                muted_fg,
                on_refresh_monitoring,
            ),
            SelectedItem::Pod(id) => super::pods::details::overview(&client_ref, id),
            SelectedItem::Image(id) => super::images::details::overview(&client_ref, id),
            SelectedItem::Volume(name) => super::volumes::details::overview(&client_ref, name),
            SelectedItem::None => v_flex().flex_1().gap(px(16.0)).into_any_element(),
        },
    };

    let actions = match selected {
        SelectedItem::Container(id) => super::containers::actions::secondary_actions(
            client.clone(),
            id.clone(),
            header_title.clone(),
            has_healthcheck,
            capabilities.manual_health_check,
            capabilities.kube_generation,
        ),
        SelectedItem::Pod(id) if capabilities.kube_generation => {
            super::pods::actions::secondary_actions(client.clone(), id.clone())
        }
        SelectedItem::Image(id) => {
            super::images::actions::secondary_actions(client.clone(), id.clone())
        }
        _ => div().into_any_element(),
    };

    let controls = match selected {
        SelectedItem::Container(id) => {
            let status = client_ref
                .containers()
                .iter()
                .map(container_summary)
                .find(|container| container.id == *id)
                .map(|container| ContainerStatus::from(container.status))
                .unwrap_or(ContainerStatus::Unknown);
            super::containers::actions::controls(
                client.clone(),
                id.clone(),
                header_title.clone(),
                status,
            )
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
