use gpui::AnyElement;
use gpui::IntoElement;
use gpui::ParentElement;
use gpui::Styled;
use gpui::px;
use gpui_component::v_flex;
use pods_core::domain::PodStatus;
use pods_core::i18n::gettext;

use super::pod_status_tag;

use super::super::super::components::property_table;

use crate::state::ClientEntity;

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
