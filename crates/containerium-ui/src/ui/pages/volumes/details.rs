use gpui::AnyElement;
use gpui::IntoElement;
use gpui::ParentElement;
use gpui::Styled;
use gpui::px;
use gpui_component::v_flex;
use pods_core::i18n::gettext;

use super::super::super::components::property_table;

use crate::state::ClientEntity;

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
