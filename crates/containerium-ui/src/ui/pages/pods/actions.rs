use crate::state::ClientEntity;
use crate::ui::components::{IconActionTone, icon_action_button};
use containerium_core::i18n::gettext;
use gpui::prelude::*;
use gpui::{AnyElement, Entity, IntoElement};
use gpui_component::h_flex;
use gpui_kit_assets::IconName;

pub(in crate::ui::pages) fn secondary_actions(
    client: Entity<ClientEntity>,
    id: String,
) -> AnyElement {
    h_flex()
        .child(
            icon_action_button(
                "generate-pod-yaml",
                IconName::Code,
                gettext("Kubernetes YAML"),
                IconActionTone::Quiet,
            )
            .on_click(move |_, _, cx| {
                client.update(cx, |client, cx| {
                    client.generate_kube_yaml(id.clone(), true, cx)
                })
            }),
        )
        .into_any_element()
}
