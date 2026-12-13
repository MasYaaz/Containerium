use containerium_core::domain::ContainerStatus;
use containerium_core::i18n::gettext;
use gpui::prelude::*;
use gpui::{AnyElement, Entity, IntoElement, ParentElement, px};
use gpui_component::h_flex;
use gpui_kit_assets::IconName;

use super::dialogs as container_dialogs;
use crate::state::ClientEntity;
use crate::state::ResourceAction;
use crate::ui::components::confirm_dialog::open_confirm_dialog;
use crate::ui::components::{IconActionTone, icon_action_button};

pub(in crate::ui::pages) fn secondary_actions(
    client: Entity<ClientEntity>,
    id: String,
    name: String,
    has_healthcheck: bool,
    manual_health_check: bool,
) -> AnyElement {
    let mut buttons = h_flex().gap(px(6.0)).flex_wrap();
    let c = client.clone();
    let rename_id = id.clone();
    let rename_name = name.clone();
    buttons = buttons.child(
        icon_action_button(
            "rename-container",
            IconName::Pencil,
            gettext("Rename"),
            IconActionTone::Quiet,
        )
        .on_click(move |_, window, cx| {
            container_dialogs::open_rename_container_dialog(
                c.clone(),
                rename_id.clone(),
                rename_name.clone(),
                window,
                cx,
            )
        }),
    );
    let c = client.clone();
    let commit_id = id.clone();
    buttons = buttons.child(
        icon_action_button(
            "commit-container",
            IconName::GitCommitHorizontal,
            gettext("Commit"),
            IconActionTone::Quiet,
        )
        .on_click(move |_, window, cx| {
            container_dialogs::open_commit_container_dialog(
                c.clone(),
                commit_id.clone(),
                window,
                cx,
            )
        }),
    );
    let c = client.clone();
    let upload_id = id.clone();
    buttons = buttons.child(
        icon_action_button(
            "copy-to-container",
            IconName::ArrowDownToLine,
            gettext("Copy In"),
            IconActionTone::Quiet,
        )
        .on_click(move |_, window, cx| {
            container_dialogs::open_container_copy_dialog(
                c.clone(),
                upload_id.clone(),
                true,
                window,
                cx,
            )
        }),
    );
    let c = client.clone();
    let download_id = id.clone();
    buttons = buttons.child(
        icon_action_button(
            "copy-from-container",
            IconName::ArrowUpFromLine,
            gettext("Copy Out"),
            IconActionTone::Quiet,
        )
        .on_click(move |_, window, cx| {
            container_dialogs::open_container_copy_dialog(
                c.clone(),
                download_id.clone(),
                false,
                window,
                cx,
            )
        }),
    );
    if manual_health_check && has_healthcheck {
        let c = client.clone();
        let health_id = id.clone();
        buttons = buttons.child(
            icon_action_button(
                "healthcheck-container",
                IconName::HeartPulse,
                gettext("Health Check"),
                IconActionTone::Quiet,
            )
            .on_click(move |_, _, cx| {
                c.update(cx, |c, cx| c.healthcheck_container(health_id.clone(), cx))
            }),
        );
    }
    buttons.into_any_element()
}

pub(in crate::ui::pages) fn controls(
    client: Entity<ClientEntity>,
    id: String,
    name: String,
    status: ContainerStatus,
    pending: Option<ResourceAction>,
) -> AnyElement {
    let mut controls = h_flex()
        .items_center()
        .flex_wrap()
        .justify_end()
        .gap(px(6.0));
    if pending.is_none() && status.can_start() {
        let c = client.clone();
        let action_id = id.clone();
        controls = controls.child(
            icon_action_button(
                "details-start-container",
                IconName::Play,
                gettext("Start container"),
                IconActionTone::Primary,
            )
            .on_click(move |_, _, cx| {
                c.update(cx, |c, cx| c.start_container(action_id.clone(), cx))
            }),
        );
    }
    if pending.is_none() && status.can_restart() {
        let c = client.clone();
        let action_id = id.clone();
        controls = controls.child(
            icon_action_button(
                "details-restart-container",
                IconName::RefreshCw,
                gettext("Restart container"),
                IconActionTone::Quiet,
            )
            .on_click(move |_, _, cx| {
                c.update(cx, |c, cx| c.restart_container(action_id.clone(), cx))
            }),
        );
    }
    if pending.is_none() && status.can_stop() {
        let c = client.clone();
        let action_id = id.clone();
        controls = controls.child(
            icon_action_button(
                "details-stop-container",
                IconName::Square,
                gettext("Stop container"),
                IconActionTone::Quiet,
            )
            .on_click(move |_, _, cx| {
                c.update(cx, |c, cx| c.stop_container(action_id.clone(), cx))
            }),
        );
    }
    if pending.is_none() && status.can_pause() {
        let c = client.clone();
        let action_id = id.clone();
        controls = controls.child(
            icon_action_button(
                "details-pause-container",
                IconName::Pause,
                gettext("Pause container"),
                IconActionTone::Quiet,
            )
            .on_click(move |_, _, cx| {
                c.update(cx, |c, cx| c.pause_container(action_id.clone(), cx))
            }),
        );
    }
    if pending.is_none() && status.can_resume() {
        let c = client.clone();
        let action_id = id.clone();
        controls = controls.child(
            icon_action_button(
                "details-resume-container",
                IconName::Play,
                gettext("Resume container"),
                IconActionTone::Primary,
            )
            .on_click(move |_, _, cx| {
                c.update(cx, |c, cx| c.unpause_container(action_id.clone(), cx))
            }),
        );
    }
    if pending.is_none() && status.can_force_delete() {
        let c = client;
        let action_id = id;
        controls = controls.child(
            icon_action_button(
                "details-delete-container",
                IconName::Trash,
                gettext("Delete container"),
                IconActionTone::Danger,
            )
            .on_click(move |_, window, cx| {
                let c2 = c.clone();
                let delete_id = action_id.clone();
                let delete_name = name.clone();
                open_confirm_dialog(
                    gettext("Delete Container"),
                    format!("{} {delete_name}?", gettext("Delete")),
                    gettext("Delete"),
                    move |cx| {
                        c2.update(cx, |c, cx| c.delete_container(delete_id.clone(), true, cx))
                    },
                    window,
                    cx,
                );
            }),
        );
    }
    if let Some(action) = pending {
        controls = controls.child(super::super::pending_action_button(
            "details-pending-action",
            action,
        ));
    }
    controls.into_any_element()
}
