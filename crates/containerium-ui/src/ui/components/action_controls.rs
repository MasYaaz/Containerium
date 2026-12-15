use containerium_core::domain::ContainerStatus;
use containerium_core::i18n::gettext;
use gpui::Anchor;
use gpui::App;
use gpui::ElementId;
use gpui::Entity;
use gpui::SharedString;
use gpui::Window;
use gpui::prelude::*;
use gpui_component::Disableable;
use gpui_component::Sizable;
use gpui_component::button::Button;
use gpui_component::button::ButtonVariants;
use gpui_component::h_flex;
use gpui_component::menu::DropdownMenu;
use gpui_component::menu::PopupMenuItem;
use gpui_component::separator::Separator;
use gpui_component::spinner::Spinner;
use gpui_kit_assets::IconName;

use super::button::{IconActionTone, compact_icon_action_button, icon_action_button};
use super::confirm_dialog::open_confirm_dialog;
use crate::state::ClientEntity;
use crate::state::ResourceAction;

#[derive(Clone, Copy)]
pub enum ActionSize {
    Compact,
    Regular,
}

fn key_id(tag: &'static str, key: &'static str) -> &'static str {
    match (tag, key) {
        ("grid", "start") => "grid-container-start",
        ("grid", "restart") => "grid-container-restart",
        ("grid", "stop") => "grid-container-stop",
        ("grid", "pause") => "grid-container-pause",
        ("grid", "resume") => "grid-container-resume",
        ("grid", "delete") => "grid-container-delete",
        ("row", "start") => "start-c",
        ("row", "restart") => "restart-c",
        ("row", "stop") => "stop-c",
        ("row", "pause") => "pause-c",
        ("row", "resume") => "resume-c",
        ("row", "delete") => "del-c",
        ("details", "start") => "details-start-container",
        ("details", "restart") => "details-restart-container",
        ("details", "stop") => "details-stop-container",
        ("details", "pause") => "details-pause-container",
        ("details", "resume") => "details-resume-container",
        ("details", "delete") => "details-delete-container",
        _ => "container-action",
    }
}

fn pending_action_label(action: ResourceAction) -> SharedString {
    gettext(match action {
        ResourceAction::Start => "Starting",
        ResourceAction::Stop => "Stopping",
        ResourceAction::Restart => "Restarting",
        ResourceAction::Pause => "Pausing",
        ResourceAction::Resume => "Resuming",
    })
    .into()
}

pub(crate) fn pending_action_button(id: impl Into<ElementId>, action: ResourceAction) -> Button {
    let label = pending_action_label(action);
    Button::new(id)
        .ghost()
        .xsmall()
        .disabled(true)
        .child(Spinner::new().xsmall())
        .tooltip(label.clone())
        .accessibility_label(label)
}

pub(crate) fn pending_or_disabled_action_button(
    id: impl Into<ElementId> + Copy,
    action: ResourceAction,
    pending: Option<ResourceAction>,
    button: Button,
) -> Button {
    if pending == Some(action) {
        pending_action_button(id, action)
    } else {
        button.disabled(pending.is_some())
    }
}

pub fn pending_resource_state(action: ResourceAction) -> impl IntoElement {
    h_flex()
        .items_center()
        .justify_center()
        .gap(gpui::px(8.0))
        .text_sm()
        .child(Spinner::new().xsmall())
        .child(pending_action_label(action))
}

/// Tombol aksi lifecycle container (start/restart/stop/pause/resume/delete)
/// yang menyesuaikan dengan status dan aksi pending.
pub struct ContainerActionButtons {
    tag: &'static str,
    ix: usize,
    container_id: String,
    name: String,
    status: ContainerStatus,
    pending: Option<ResourceAction>,
    client: Entity<ClientEntity>,
    size: ActionSize,
    stop_propagation: bool,
}

impl ContainerActionButtons {
    pub fn new(
        tag: &'static str,
        ix: usize,
        container_id: impl Into<String>,
        name: impl Into<String>,
        status: ContainerStatus,
        pending: Option<ResourceAction>,
        client: Entity<ClientEntity>,
    ) -> Self {
        Self {
            tag,
            ix,
            container_id: container_id.into(),
            name: name.into(),
            status,
            pending,
            client,
            size: ActionSize::Compact,
            stop_propagation: true,
        }
    }

    pub fn size(mut self, size: ActionSize) -> Self {
        self.size = size;
        self
    }

    pub fn stop_propagation(mut self, stop: bool) -> Self {
        self.stop_propagation = stop;
        self
    }

    fn action_button(
        &self,
        key: &'static str,
        icon: IconName,
        label: impl Into<SharedString>,
        tone: IconActionTone,
    ) -> Button {
        let label = label.into();
        let element_id = (key_id(self.tag, key), self.ix);
        match self.size {
            ActionSize::Compact => compact_icon_action_button(element_id, icon, label, tone),
            ActionSize::Regular => icon_action_button(element_id, icon, label, tone),
        }
    }

    fn lifecycle_button(
        &self,
        action: ResourceAction,
        icon: IconName,
        label: impl Into<SharedString>,
        tone: IconActionTone,
    ) -> Option<Button> {
        let allowed = match action {
            ResourceAction::Start => self.status.can_start(),
            ResourceAction::Restart => self.status.can_restart(),
            ResourceAction::Stop => self.status.can_stop(),
            ResourceAction::Pause => self.status.can_pause(),
            ResourceAction::Resume => self.status.can_resume(),
        };
        if !allowed {
            return None;
        }
        let key = match action {
            ResourceAction::Start => "start",
            ResourceAction::Restart => "restart",
            ResourceAction::Stop => "stop",
            ResourceAction::Pause => "pause",
            ResourceAction::Resume => "resume",
        };
        let client = self.client.clone();
        let container_id = self.container_id.clone();
        let stop_propagation = self.stop_propagation;
        let button = self
            .action_button(key, icon, label, tone)
            .on_click(move |_, _, cx| {
                if stop_propagation {
                    cx.stop_propagation();
                }
                let container_id = container_id.clone();
                client.update(cx, |c, cx| match action {
                    ResourceAction::Start => c.start_container(container_id, cx),
                    ResourceAction::Restart => c.restart_container(container_id, cx),
                    ResourceAction::Stop => c.stop_container(container_id, cx),
                    ResourceAction::Pause => c.pause_container(container_id, cx),
                    ResourceAction::Resume => c.unpause_container(container_id, cx),
                });
            });
        Some(pending_or_disabled_action_button(
            (key_id(self.tag, key), self.ix),
            action,
            self.pending,
            button,
        ))
    }

    fn delete_button(&self) -> Option<Button> {
        if !self.status.can_force_delete() {
            return None;
        }
        let client = self.client.clone();
        let container_id = self.container_id.clone();
        let delete_name = self.name.clone();
        let stop_propagation = self.stop_propagation;
        let button = self
            .action_button(
                "delete",
                IconName::Trash,
                gettext("Delete container"),
                IconActionTone::Danger,
            )
            .disabled(self.pending.is_some())
            .on_click(move |_, window, cx| {
                if stop_propagation {
                    cx.stop_propagation();
                }
                let client = client.clone();
                let container_id = container_id.clone();
                open_confirm_dialog(
                    gettext("Delete Container"),
                    format!("{} {delete_name}?", gettext("Delete")),
                    gettext("Delete"),
                    move |cx| {
                        let container_id = container_id.clone();
                        client.update(cx, |c, cx| c.delete_container(container_id, true, cx));
                    },
                    window,
                    cx,
                );
            });
        Some(button)
    }
}

impl IntoElement for ContainerActionButtons {
    type Element = gpui::Div;

    fn into_element(self) -> Self::Element {
        let buttons = [
            self.lifecycle_button(
                ResourceAction::Start,
                IconName::Play,
                gettext("Start container"),
                IconActionTone::Primary,
            ),
            self.lifecycle_button(
                ResourceAction::Restart,
                IconName::RefreshCw,
                gettext("Restart container"),
                IconActionTone::Quiet,
            ),
            self.lifecycle_button(
                ResourceAction::Stop,
                IconName::Square,
                gettext("Stop container"),
                IconActionTone::Quiet,
            ),
            self.lifecycle_button(
                ResourceAction::Pause,
                IconName::Pause,
                gettext("Pause container"),
                IconActionTone::Quiet,
            ),
            self.lifecycle_button(
                ResourceAction::Resume,
                IconName::Play,
                gettext("Resume container"),
                IconActionTone::Primary,
            ),
            self.delete_button(),
        ];
        let mut row = h_flex().gap(gpui::px(4.0)).items_center();
        for button in buttons.into_iter().flatten() {
            row = row.child(button);
        }
        row
    }
}

/// Callback dialog untuk aksi sekunder container (rename/commit/copy).
#[derive(Clone, Copy)]
pub struct ContainerActionDialogs {
    pub rename: fn(Entity<ClientEntity>, String, String, &mut Window, &mut App),
    pub commit: fn(Entity<ClientEntity>, String, &mut Window, &mut App),
    pub copy: fn(Entity<ClientEntity>, String, bool, &mut Window, &mut App),
}

/// Tombol aksi header detail container yang dikelompokkan:
/// primary (Start/Resume/Stop berlabel + ikon), lifecycle lain ikon-only,
/// menu `...` untuk aksi sekunder, lalu divider dan Delete.
pub fn container_detail_actions(
    id: String,
    name: String,
    status: ContainerStatus,
    pending: Option<ResourceAction>,
    client: Entity<ClientEntity>,
    has_healthcheck: bool,
    manual_health_check: bool,
    dialogs: ContainerActionDialogs,
) -> impl IntoElement {
    let buttons = ContainerActionButtons::new(
        "details",
        0,
        id.clone(),
        name.clone(),
        status,
        pending,
        client.clone(),
    )
    .size(ActionSize::Regular)
    .stop_propagation(false);

    let primary_action = if status.can_start() {
        Some(ResourceAction::Start)
    } else if status.can_resume() {
        Some(ResourceAction::Resume)
    } else if status.can_stop() {
        Some(ResourceAction::Stop)
    } else {
        None
    };

    let primary = primary_action.and_then(|action| {
        let (key, icon, label) = match action {
            ResourceAction::Start => ("start", IconName::Play, gettext("Start")),
            ResourceAction::Resume => ("resume", IconName::Play, gettext("Resume")),
            ResourceAction::Stop => ("stop", IconName::Square, gettext("Stop")),
            _ => return None,
        };
        let element_id = (key_id("details", key), 0usize);
        let client = client.clone();
        let container_id = id.clone();
        let button = Button::new(element_id)
            .primary()
            .small()
            .icon(icon)
            .label(label.clone())
            .tooltip(label)
            .on_click(move |_, _, cx| {
                let container_id = container_id.clone();
                client.update(cx, |c, cx| match action {
                    ResourceAction::Start => c.start_container(container_id, cx),
                    ResourceAction::Resume => c.unpause_container(container_id, cx),
                    ResourceAction::Stop => c.stop_container(container_id, cx),
                    _ => {}
                });
            });
        Some(pending_or_disabled_action_button(
            element_id, action, pending, button,
        ))
    });

    let mut lifecycle = h_flex().gap(gpui::px(4.0)).items_center();
    lifecycle = lifecycle.when_some(primary, |row, button| row.child(button));
    for (action, icon, label) in [
        (
            ResourceAction::Start,
            IconName::Play,
            gettext("Start container"),
        ),
        (
            ResourceAction::Restart,
            IconName::RefreshCw,
            gettext("Restart container"),
        ),
        (
            ResourceAction::Stop,
            IconName::Square,
            gettext("Stop container"),
        ),
        (
            ResourceAction::Pause,
            IconName::Pause,
            gettext("Pause container"),
        ),
        (
            ResourceAction::Resume,
            IconName::Play,
            gettext("Resume container"),
        ),
    ] {
        if Some(action) == primary_action {
            continue;
        }
        if let Some(button) = buttons.lifecycle_button(action, icon, label, IconActionTone::Quiet) {
            lifecycle = lifecycle.child(button);
        }
    }

    let menu_client = client.clone();
    let menu_id = id.clone();
    let menu_name = name.clone();
    let more_button = Button::new(("details-more-container", 0usize))
        .ghost()
        .small()
        .icon(IconName::Ellipsis)
        .tooltip(gettext("More actions"))
        .accessibility_label(gettext("More actions"))
        .disabled(pending.is_some())
        .dropdown_menu_with_anchor(Anchor::BottomRight, move |menu, _, _| {
            let c_rename = menu_client.clone();
            let rename_id = menu_id.clone();
            let rename_name = menu_name.clone();
            let c_commit = menu_client.clone();
            let commit_id = menu_id.clone();
            let c_copy_in = menu_client.clone();
            let copy_in_id = menu_id.clone();
            let c_copy_out = menu_client.clone();
            let copy_out_id = menu_id.clone();
            let c_health = menu_client.clone();
            let health_id = menu_id.clone();
            let mut menu = menu
                .item(
                    PopupMenuItem::new(SharedString::from(gettext("Rename")))
                        .icon(IconName::Pencil)
                        .on_click(move |_, window, cx| {
                            (dialogs.rename)(
                                c_rename.clone(),
                                rename_id.clone(),
                                rename_name.clone(),
                                window,
                                cx,
                            )
                        }),
                )
                .item(
                    PopupMenuItem::new(SharedString::from(gettext("Commit")))
                        .icon(IconName::GitCommitHorizontal)
                        .on_click(move |_, window, cx| {
                            (dialogs.commit)(c_commit.clone(), commit_id.clone(), window, cx)
                        }),
                )
                .item(
                    PopupMenuItem::new(SharedString::from(gettext("Copy In")))
                        .icon(IconName::ArrowDownToLine)
                        .on_click(move |_, window, cx| {
                            (dialogs.copy)(c_copy_in.clone(), copy_in_id.clone(), true, window, cx)
                        }),
                )
                .item(
                    PopupMenuItem::new(SharedString::from(gettext("Copy Out")))
                        .icon(IconName::ArrowUpFromLine)
                        .on_click(move |_, window, cx| {
                            (dialogs.copy)(
                                c_copy_out.clone(),
                                copy_out_id.clone(),
                                false,
                                window,
                                cx,
                            )
                        }),
                );
            if manual_health_check && has_healthcheck {
                menu = menu.item(
                    PopupMenuItem::new(SharedString::from(gettext("Health Check")))
                        .icon(IconName::HeartPulse)
                        .on_click(move |_, _, cx| {
                            let health_id = health_id.clone();
                            c_health.update(cx, |c, cx| c.healthcheck_container(health_id, cx))
                        }),
                );
            }
            menu
        });

    h_flex()
        .items_center()
        .gap(gpui::px(6.0))
        .child(lifecycle)
        .child(more_button)
        .when_some(buttons.delete_button(), |row, delete| {
            row.child(Separator::vertical().h(gpui::px(20.0)))
                .child(delete)
        })
}
