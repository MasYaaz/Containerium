use crate::state::ClientEntity;
use crate::ui::components::toolbar_button;
use gpui::prelude::*;
use gpui::{AnyElement, Entity, IntoElement};
use gpui_component::h_flex;
use gpui_kit_assets::IconName;
use containerium_core::i18n::gettext;

pub(in crate::ui::pages) fn secondary_actions(
    client: Entity<ClientEntity>,
    id: String,
) -> AnyElement {
    h_flex()
        .child(
            toolbar_button(
                "generate-pod-yaml",
                IconName::Code,
                gettext("Kubernetes YAML"),
                false,
            )
            .on_click(move |_, _, cx| {
                client.update(cx, |client, cx| {
                    client.generate_kube_yaml(id.clone(), true, cx)
                })
            }),
        )
        .into_any_element()
}
