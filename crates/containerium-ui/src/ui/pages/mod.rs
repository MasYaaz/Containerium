use std::collections::HashMap;

use containerium_core::domain::ActionState;
use containerium_core::domain::ContainerStatus;
use containerium_core::domain::PodStatus;
use containerium_core::i18n::gettext;
use containerium_engine::dto;
use containerium_engine::opts;
use gpui::App;
use gpui::ClipboardItem;
use gpui::Entity;
use gpui::IntoElement;
use gpui::ParentElement;
use gpui::Render;
use gpui::SharedString;
use gpui::StatefulInteractiveElement;
use gpui::Styled;
use gpui::div;
use gpui::prelude::*;
use gpui::px;
use gpui_component::ActiveTheme;
use gpui_component::Disableable;
use gpui_component::IconName;
use gpui_component::Sizable;
use gpui_component::StyledExt;
use gpui_component::button::Button;
use gpui_component::button::ButtonVariants;
use gpui_component::checkbox::Checkbox;
use gpui_component::h_flex;
use gpui_component::input::Input;
use gpui_component::input::InputState;
use gpui_component::progress::Progress;
use gpui_component::scroll::ScrollableElement;
use gpui_component::spinner::Spinner;
use gpui_component::tag::Tag;
use gpui_component::v_flex;
use gpui_component::v_virtual_list;

use crate::state::{ClientEntity, ResourceAction};

use super::components::{
    IconActionTone, compact_icon_action_button, empty_state, page_shell, page_title,
    resource_actions, resource_row, resource_summary, scrollable_page, status_transition,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelTab {
    Containers,
    Pods,
    Images,
    ImageSearch,
    Volumes,
    Actions,
    Info,
    Settings,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectedItem {
    None,
    Container(String),
    Pod(String),
    Image(String),
    Volume(String),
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

fn pending_action_button(id: impl Into<gpui::ElementId>, action: ResourceAction) -> Button {
    let label = pending_action_label(action);
    Button::new(id)
        .ghost()
        .xsmall()
        .disabled(true)
        .child(Spinner::new().xsmall())
        .tooltip(label.clone())
        .accessibility_label(label)
}

fn pending_resource_state(action: ResourceAction) -> impl IntoElement {
    h_flex()
        .items_center()
        .justify_center()
        .gap(px(8.0))
        .text_sm()
        .child(Spinner::new().xsmall())
        .child(pending_action_label(action))
}

fn pending_or_disabled_action_button(
    id: impl Into<gpui::ElementId> + Copy,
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

pub fn short_id(id: &str) -> &str {
    id.get(..12).unwrap_or(id)
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GiB", b / GB)
    } else if b >= MB {
        format!("{:.1} MiB", b / MB)
    } else if b >= KB {
        format!("{:.0} KiB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

pub(crate) fn container_summary(container: &dto::Container) -> &dto::ContainerSummary {
    match container {
        dto::Container::Summary(summary) => summary,
        dto::Container::Inspection(inspection) => &inspection.summary,
    }
}

mod activity_log;
pub(crate) mod containers;
mod engine_info;
mod image_search;
pub(crate) mod images;
pub(crate) mod inspect;
pub(crate) mod pods;
mod settings;
pub(crate) mod volumes;
pub(crate) mod welcome;

pub use activity_log::render_activity_log_panel;
pub use containers::render_containers_panel;
pub use engine_info::render_info_panel;
pub use image_search::render_image_search_panel;
pub use images::render_images_panel;
pub use pods::render_pods_panel;
pub use settings::render_settings_panel;
pub use volumes::render_volumes_panel;
