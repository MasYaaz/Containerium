use gpui::AnyElement;
use gpui::App;
use gpui::Entity;
use gpui::IntoElement;
use gpui::ParentElement;
use gpui::Styled;
use gpui::px;
use gpui_component::ActiveTheme;
use gpui_component::IconName;
use gpui_component::v_flex;
use containerium_core::i18n::gettext;

use super::super::super::components::property_table;

use crate::state::ClientEntity;
use crate::ui::components::DetailTab;
use crate::ui::components::{detail_header, detail_page, detail_tabs};
use crate::ui::pages::inspect::InspectViewerEntity;

pub(in crate::ui::pages) fn overview(client_ref: &ClientEntity, name: &str) -> AnyElement {
    let mut overview = v_flex().flex_1().gap(px(16.0));
    if let Some(vol) = client_ref.volumes().iter().find(|v| &v.name == name) {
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
    ];
    let tabs = detail_tabs(active_tab, &tabs_spec, on_switch_tab);
    let header = detail_header(
        name.to_owned(),
        None,
        None,
        tabs,
        theme.border,
        theme.secondary,
        on_back,
    );
    let body = match active_tab {
        DetailTab::Overview => overview(&client_ref, name),
        DetailTab::Inspect => inspect_viewer
            .map(|viewer| viewer.clone().into_any_element())
            .unwrap_or_else(|| gpui::div().into_any_element()),
        _ => gpui::div().into_any_element(),
    };
    detail_page(header, body)
}
