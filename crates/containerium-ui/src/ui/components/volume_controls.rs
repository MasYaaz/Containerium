use containerium_core::i18n::gettext;
use gpui::ElementId;
use gpui::Entity;
use gpui::prelude::*;
use gpui_component::h_flex;
use gpui_kit_assets::IconName;

use super::button::{IconActionTone, compact_icon_action_button, icon_action_button};
use crate::state::ClientEntity;

/// Tombol aksi sekunder volume untuk header detail (sejajar judul).
pub fn volume_secondary_actions(name: String, client: Entity<ClientEntity>) -> impl IntoElement {
    h_flex().gap(gpui::px(6.0)).child(
        icon_action_button(
            "delete-volume",
            IconName::Trash,
            gettext("Delete Volume"),
            IconActionTone::Danger,
        )
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            let name = name.clone();
            client.update(cx, |c, cx| c.delete_volume(name, false, cx));
        }),
    )
}

/// Tombol delete volume untuk baris list.
pub fn volume_delete_button(
    id: impl Into<ElementId>,
    volume_name: String,
    client: Entity<ClientEntity>,
) -> impl IntoElement {
    compact_icon_action_button(
        id,
        IconName::Trash,
        gettext("Delete volume"),
        IconActionTone::Danger,
    )
    .on_click(move |_, _, cx| {
        cx.stop_propagation();
        let volume_name = volume_name.clone();
        client.update(cx, |c, cx| c.delete_volume(volume_name, false, cx));
    })
}
