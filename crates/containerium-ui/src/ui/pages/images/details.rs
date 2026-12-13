use gpui::AnyElement;
use gpui::App;
use gpui::Entity;
use gpui::IntoElement;
use gpui::ParentElement;
use gpui::SharedString;
use gpui::Styled;
use gpui::div;
use gpui::px;
use gpui_component::ActiveTheme;
use gpui_component::IconName;
use gpui_component::StyledExt;
use gpui_component::v_flex;
use containerium_core::i18n::gettext;

use super::super::super::components::property_table;

use crate::state::ClientEntity;
use crate::ui::components::DetailTab;
use crate::ui::components::{detail_header, detail_page, detail_tabs};
use crate::ui::pages::inspect::InspectViewerEntity;

use super::super::{format_bytes, short_id};

pub(in crate::ui::pages) fn overview(client_ref: &ClientEntity, id: &str) -> AnyElement {
    let mut overview = v_flex().flex_1().gap(px(16.0));
    if let Some(img) = client_ref.images().iter().find(|i| &i.id == id) {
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
    let actions = super::actions::secondary_actions(client.clone(), id.to_owned());
    let header = detail_header(
        title,
        None,
        Some(actions),
        tabs,
        theme.border,
        theme.secondary,
        on_back,
    );
    let body = match active_tab {
        DetailTab::Overview => overview(&client_ref, id),
        DetailTab::Inspect => inspect_viewer
            .map(|viewer| viewer.clone().into_any_element())
            .unwrap_or_else(|| div().into_any_element()),
        DetailTab::History => {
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
                    gpui_component::h_flex()
                        .justify_between()
                        .items_center()
                        .px(px(12.0))
                        .py(px(8.0))
                        .rounded(px(8.0))
                        .border_1()
                        .border_color(theme.border)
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
                                .child(div().text_xs().text_color(theme.muted_foreground).child(
                                    SharedString::from(
                                        entry.created_by.clone().unwrap_or_default(),
                                    ),
                                )),
                        )
                        .child(div().text_xs().text_color(theme.muted_foreground).child(
                            SharedString::from(format!(
                                    "{created} · {}",
                                    entry
                                        .size
                                        .map(format_bytes)
                                        .unwrap_or_else(|| gettext("Unknown size"))
                                )),
                        ))
                }))
                .into_any_element()
        }
        _ => div().into_any_element(),
    };
    detail_page(header, body)
}
