use gpui::ParentElement;
use gpui::SharedString;
use gpui::Styled;
use gpui_component::Sizable;
use gpui_component::tag::Tag;

#[derive(Clone, Copy)]
pub enum StatusBadgeTone {
    Success,
    Warning,
    Danger,
    Info,
    Neutral,
}

pub fn status_badge(label: impl Into<SharedString>, tone: StatusBadgeTone) -> Tag {
    let label = label.into();
    match tone {
        StatusBadgeTone::Success => Tag::success()
            .small()
            .text_color(gpui::rgb(0xFFFFFF))
            .child(label),
        StatusBadgeTone::Warning => Tag::warning().small().child(label),
        StatusBadgeTone::Danger => Tag::danger()
            .small()
            .text_color(gpui::rgb(0xFFFFFF))
            .child(label),
        StatusBadgeTone::Info => Tag::info().small().child(label),
        StatusBadgeTone::Neutral => Tag::secondary().small().child(label),
    }
}
