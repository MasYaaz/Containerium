use containerium_core::domain::PodStatus;
use containerium_core::i18n::gettext;
use gpui::Entity;
use gpui::prelude::*;
use gpui_component::h_flex;
use gpui_kit_assets::IconName;

use super::action_controls::{pending_action_button, pending_or_disabled_action_button};
use super::button::{IconActionTone, compact_icon_action_button, icon_action_button};
use crate::state::ClientEntity;
use crate::state::ResourceAction;

/// Tombol aksi lifecycle pod (start/stop/restart/pause/resume/delete)
/// yang menyesuaikan dengan status dan aksi pending.
pub struct PodActionButtons {
    ix: usize,
    pod_id: String,
    status: PodStatus,
    pending: Option<ResourceAction>,
    client: Entity<ClientEntity>,
}

impl PodActionButtons {
    pub fn new(
        ix: usize,
        pod_id: impl Into<String>,
        status: PodStatus,
        pending: Option<ResourceAction>,
        client: Entity<ClientEntity>,
    ) -> Self {
        Self {
            ix,
            pod_id: pod_id.into(),
            status,
            pending,
            client,
        }
    }
}

fn pod_key(action: ResourceAction) -> &'static str {
    match action {
        ResourceAction::Start => "start-p",
        ResourceAction::Stop => "stop-p",
        ResourceAction::Restart => "restart-p",
        ResourceAction::Pause => "pause-p",
        ResourceAction::Resume => "resume-p",
    }
}

impl IntoElement for PodActionButtons {
    type Element = gpui::Div;

    fn into_element(self) -> Self::Element {
        let PodActionButtons {
            ix,
            pod_id,
            status,
            pending,
            client,
        } = self;

        let click = move |c: Entity<ClientEntity>, id: String, action: ResourceAction| {
            move |_: &gpui::ClickEvent, _: &mut gpui::Window, cx: &mut gpui::App| {
                cx.stop_propagation();
                let id = id.clone();
                c.update(cx, |c, cx| match action {
                    ResourceAction::Start => c.start_pod(id, cx),
                    ResourceAction::Stop => c.stop_pod(id, cx),
                    ResourceAction::Restart => c.restart_pod(id, cx),
                    ResourceAction::Pause => c.pause_pod(id, cx),
                    ResourceAction::Resume => c.unpause_pod(id, cx),
                });
            }
        };

        let mut row = h_flex().gap(gpui::px(6.0)).items_center();

        let lifecycle =
            |row: gpui::Div,
             action: ResourceAction,
             icon: IconName,
             label: String,
             tone: IconActionTone|
             -> gpui::Div {
                let allowed = match action {
                    ResourceAction::Start => status.can_start(),
                    ResourceAction::Stop => status.can_stop(),
                    ResourceAction::Restart => status.can_restart(),
                    ResourceAction::Pause => status.can_pause(),
                    ResourceAction::Resume => status.can_resume(),
                };
                if !allowed {
                    return row;
                }
                let is_pending_guarded = matches!(
                    action,
                    ResourceAction::Restart | ResourceAction::Pause | ResourceAction::Resume
                );
                if is_pending_guarded && pending.is_some() {
                    return row;
                }
                let key = pod_key(action);
                let button = compact_icon_action_button((key, ix), icon, label, tone)
                    .on_click(click(client.clone(), pod_id.clone(), action));
                row.child(pending_or_disabled_action_button(
                    (key, ix),
                    action,
                    pending,
                    button,
                ))
            };

        row = lifecycle(
            row,
            ResourceAction::Start,
            IconName::Play,
            gettext("Start pod"),
            IconActionTone::Primary,
        );
        row = lifecycle(
            row,
            ResourceAction::Stop,
            IconName::Square,
            gettext("Stop pod"),
            IconActionTone::Quiet,
        );
        row = lifecycle(
            row,
            ResourceAction::Restart,
            IconName::RefreshCw,
            gettext("Restart pod"),
            IconActionTone::Quiet,
        );
        row = lifecycle(
            row,
            ResourceAction::Pause,
            IconName::Pause,
            gettext("Pause pod"),
            IconActionTone::Quiet,
        );
        row = lifecycle(
            row,
            ResourceAction::Resume,
            IconName::Play,
            gettext("Resume pod"),
            IconActionTone::Primary,
        );

        if pending.is_none() {
            let c = client.clone();
            let id = pod_id.clone();
            row = row.child(
                compact_icon_action_button(
                    ("del-p", ix),
                    IconName::Trash,
                    gettext("Delete pod"),
                    IconActionTone::Danger,
                )
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    let id = id.clone();
                    c.update(cx, |c, cx| c.delete_pod(id, true, cx));
                }),
            );
        }

        if let Some(action) = pending
            .filter(|action| *action != ResourceAction::Start && *action != ResourceAction::Stop)
        {
            row = row.child(pending_action_button(("pod-pending-action", ix), action));
        }

        row
    }
}

/// Tombol aksi sekunder pod: Kubernetes YAML.
pub fn pod_secondary_actions(id: String, client: Entity<ClientEntity>) -> impl IntoElement {
    icon_action_button(
        "generate-pod-yaml",
        IconName::Code,
        gettext("Kubernetes YAML"),
        IconActionTone::Quiet,
    )
    .on_click(move |_, _, cx| {
        let id = id.clone();
        client.update(cx, |client, cx| client.generate_kube_yaml(id, true, cx))
    })
}
