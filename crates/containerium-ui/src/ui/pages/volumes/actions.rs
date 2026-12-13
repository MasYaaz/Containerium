use super::*;

pub(super) fn create_button(client: Entity<ClientEntity>) -> impl IntoElement {
    Button::new("toolbar-create-volume")
        .primary()
        .small()
        .icon(IconName::Plus)
        .tooltip(gettext("Create volume"))
        .accessibility_label(gettext("Create volume"))
        .on_click(move |_, window, cx| {
            super::dialogs::open_create_volume_dialog(client.clone(), window, cx);
        })
}

pub(super) fn prune_button(client: Entity<ClientEntity>) -> impl IntoElement {
    Button::new("toolbar-prune-volumes")
        .outline()
        .small()
        .icon(gpui_kit_assets::IconName::Trash)
        .tooltip(gettext("Prune unused volumes"))
        .accessibility_label(gettext("Prune volumes"))
        .on_click(move |_, window, cx| {
            let client = client.clone();
            crate::ui::components::confirm_dialog::open_prune_confirm_dialog(
                gettext("Prune Volumes"),
                gettext("Remove all unused volumes?"),
                move |cx| {
                    client.update(cx, |client, cx| {
                        client.prune_volumes(opts::VolumesPruneOpts::default(), cx);
                    });
                },
                window,
                cx,
            );
        })
}

pub(super) fn delete_button(
    index: usize,
    name: String,
    client: Entity<ClientEntity>,
) -> impl IntoElement {
    compact_icon_action_button(
        ("del-v", index),
        gpui_kit_assets::IconName::Trash,
        gettext("Delete volume"),
        IconActionTone::Danger,
    )
    .on_click(move |_, _, cx| {
        cx.stop_propagation();
        client.update(cx, |client, cx| {
            client.delete_volume(name.clone(), false, cx);
        });
    })
}
