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
use containerium_core::domain::PodStatus;
use containerium_core::i18n::gettext;

use super::pod_status_tag;

use super::super::super::components::property_table;

use crate::state::ClientEntity;
use crate::ui::components::DetailTab;
use crate::ui::components::{detail_header, detail_page, detail_tabs};
use crate::ui::pages::inspect::InspectViewerEntity;

pub(in crate::ui::pages) fn overview(client_ref: &ClientEntity, id: &str) -> AnyElement {
    let mut overview = v_flex().flex_1().gap(px(16.0));
    if let Some(p) = client_ref.pods().iter().find(|p| &p.id == id) {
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
    let actions = capabilities
        .kube_generation
        .then(|| super::actions::secondary_actions(client.clone(), id.to_owned()));
    let header = detail_header(
        title,
        None,
        actions,
        tabs,
        theme.border,
        theme.secondary,
        on_back,
    );
    let body = match active_tab {
        DetailTab::Overview => overview(&client_ref, id),
        DetailTab::Inspect => inspect_viewer
            .map(|viewer| viewer.clone().into_any_element())
            .unwrap_or_else(|| gpui::div().into_any_element()),
        _ => gpui::div().into_any_element(),
    };
    detail_page(header, body)
}
