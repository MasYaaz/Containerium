use containerium_core::i18n::gettext;
use gpui::ElementId;
use gpui::Entity;
use gpui::prelude::*;
use gpui_component::h_flex;
use gpui_kit_assets::IconName;

use super::button::{IconActionTone, compact_icon_action_button, icon_action_button};
use crate::state::ClientEntity;

/// Callback dialog untuk aksi sekunder image (add tag, remove tag, push).
#[derive(Clone, Copy)]
pub struct ImageActionDialogs {
    pub tag: fn(Entity<ClientEntity>, String, &mut gpui::Window, &mut gpui::App),
    pub untag: fn(Entity<ClientEntity>, String, &mut gpui::Window, &mut gpui::App),
    pub push: fn(Entity<ClientEntity>, String, &mut gpui::Window, &mut gpui::App),
}

/// Tombol aksi sekunder image: Add Tag, Remove Tag, Push.
pub fn image_secondary_actions(
    id: String,
    client: Entity<ClientEntity>,
    dialogs: ImageActionDialogs,
) -> impl IntoElement {
    let c = client.clone();
    let tag_id = id.clone();
    let add_tag = icon_action_button(
        "tag-image",
        IconName::Tag,
        gettext("Add Tag"),
        IconActionTone::Quiet,
    )
    .on_click(move |_, window, cx| (dialogs.tag)(c.clone(), tag_id.clone(), window, cx));
    let c = client.clone();
    let untag_id = id.clone();
    let remove_tag = icon_action_button(
        "untag-image",
        IconName::TagX,
        gettext("Remove Tag"),
        IconActionTone::Quiet,
    )
    .on_click(move |_, window, cx| (dialogs.untag)(c.clone(), untag_id.clone(), window, cx));
    let c = client.clone();
    let push_id = id;
    let push = icon_action_button(
        "push-image",
        IconName::ArrowUp,
        gettext("Push"),
        IconActionTone::Primary,
    )
    .on_click(move |_, window, cx| (dialogs.push)(c.clone(), push_id.clone(), window, cx));

    h_flex()
        .gap(gpui::px(6.0))
        .child(add_tag)
        .child(remove_tag)
        .child(push)
}

/// Tombol delete image untuk baris list.
pub fn image_delete_button(
    id: impl Into<ElementId>,
    image_id: String,
    client: Entity<ClientEntity>,
) -> impl IntoElement {
    compact_icon_action_button(
        id,
        IconName::Trash,
        gettext("Delete image"),
        IconActionTone::Danger,
    )
    .on_click(move |_, _, cx| {
        cx.stop_propagation();
        let image_id = image_id.clone();
        client.update(cx, |c, cx| {
            c.delete_image(image_id, false, cx);
        });
    })
}
