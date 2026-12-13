use gpui::AnyElement;
use gpui::IntoElement;
use gpui::ParentElement;
use gpui::Styled;
use gpui::px;
use gpui_component::v_flex;
use pods_core::i18n::gettext;

use super::super::super::components::property_table;

use crate::state::ClientEntity;

use super::super::format_bytes;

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
