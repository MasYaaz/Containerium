use containerium_core::domain::PodStatus;
use gpui_component::tag::Tag;

use crate::ui::components::status_badge::{StatusBadgeTone, status_badge};

pub(in crate::ui::pages) fn pod_status_tag(status: PodStatus) -> Tag {
    let tone = match status {
        PodStatus::Running => StatusBadgeTone::Success,
        PodStatus::Paused | PodStatus::Degraded => StatusBadgeTone::Warning,
        PodStatus::Dead | PodStatus::Error | PodStatus::Exited => StatusBadgeTone::Danger,
        _ if status.is_transition() => StatusBadgeTone::Info,
        _ => StatusBadgeTone::Neutral,
    };
    status_badge(status.to_string(), tone)
}
