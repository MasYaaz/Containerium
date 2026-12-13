use gpui_component::tag::Tag;
use containerium_core::domain::ContainerStatus;
use containerium_core::i18n::gettext;

use crate::ui::components::status_badge::{StatusBadgeTone, status_badge};

pub(in crate::ui::pages) fn container_status_tag(status: ContainerStatus) -> Tag {
    let label = match status {
        ContainerStatus::Running => gettext("Menyala"),
        ContainerStatus::Dead | ContainerStatus::Exited | ContainerStatus::Stopped => {
            gettext("Mati")
        }
        _ => status.to_string(),
    };
    let tone = match status {
        ContainerStatus::Running => StatusBadgeTone::Success,
        ContainerStatus::Paused => StatusBadgeTone::Warning,
        ContainerStatus::Dead | ContainerStatus::Exited | ContainerStatus::Stopped => {
            StatusBadgeTone::Danger
        }
        _ if status.is_transition() => StatusBadgeTone::Info,
        _ => StatusBadgeTone::Neutral,
    };
    status_badge(label, tone)
}
