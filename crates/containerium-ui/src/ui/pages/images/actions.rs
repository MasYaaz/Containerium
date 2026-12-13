use super::dialogs as image_dialogs;
use crate::state::ClientEntity;
use crate::ui::components::toolbar_button;
use containerium_core::i18n::gettext;
use gpui::prelude::*;
use gpui::{AnyElement, Entity, IntoElement, ParentElement, px};
use gpui_component::h_flex;
use gpui_kit_assets::IconName;

pub(in crate::ui::pages) fn secondary_actions(
    client: Entity<ClientEntity>,
    id: String,
) -> AnyElement {
    let c = client.clone();
    let tag_id = id.clone();
    let add_tag = toolbar_button("tag-image", IconName::Tag, gettext("Add Tag"), false).on_click(
        move |_, window, cx| {
            image_dialogs::open_image_tag_dialog(c.clone(), tag_id.clone(), window, cx)
        },
    );
    let c = client.clone();
    let untag_id = id.clone();
    let remove_tag = toolbar_button("untag-image", IconName::TagX, gettext("Remove Tag"), false)
        .on_click(move |_, window, cx| {
            image_dialogs::open_image_untag_dialog(c.clone(), untag_id.clone(), window, cx)
        });
    h_flex()
        .gap(px(6.0))
        .child(add_tag)
        .child(remove_tag)
        .child(
            toolbar_button("push-image", IconName::ArrowUp, gettext("Push"), true).on_click(
                move |_, window, cx| {
                    image_dialogs::open_push_image_dialog(client.clone(), id.clone(), window, cx)
                },
            ),
        )
        .into_any_element()
}
