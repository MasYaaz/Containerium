use gpui::ElementId;
use gpui::SharedString;
use gpui::prelude::FluentBuilder;
use gpui_component::Icon;
use gpui_component::Sizable;
use gpui_component::button::Button;
use gpui_component::button::ButtonVariants;

#[derive(Clone, Copy)]
pub enum IconActionTone {
    Quiet,
    Primary,
    Danger,
}

fn action_button(
    id: impl Into<ElementId>,
    icon: impl Into<Icon>,
    label: impl Into<SharedString>,
    tone: IconActionTone,
    compact: bool,
) -> Button {
    let label = label.into();
    let button = Button::new(id)
        .when(compact, |button| button.xsmall())
        .when(!compact, |button| button.small())
        .icon(icon.into())
        .tooltip(label.clone())
        .accessibility_label(label);

    match tone {
        IconActionTone::Quiet => button.ghost(),
        IconActionTone::Primary => button.primary(),
        IconActionTone::Danger => button.danger(),
    }
}

pub fn icon_action_button(
    id: impl Into<ElementId>,
    icon: impl Into<Icon>,
    label: impl Into<SharedString>,
    tone: IconActionTone,
) -> Button {
    action_button(id, icon, label, tone, false)
}

pub fn compact_icon_action_button(
    id: impl Into<ElementId>,
    icon: impl Into<Icon>,
    label: impl Into<SharedString>,
    tone: IconActionTone,
) -> Button {
    action_button(id, icon, label, tone, true)
}

pub fn toolbar_button(
    id: impl Into<ElementId>,
    icon: impl Into<Icon>,
    label: impl Into<SharedString>,
    selected: bool,
) -> Button {
    let label = label.into();
    let button = Button::new(id)
        .small()
        .icon(icon.into())
        .label(label.clone())
        .tooltip(label.clone())
        .accessibility_label(label);

    if selected {
        button.primary()
    } else {
        button.outline()
    }
}

pub fn icon_toolbar_button(
    id: impl Into<ElementId>,
    icon: impl Into<Icon>,
    label: impl Into<SharedString>,
    selected: bool,
) -> Button {
    let label = label.into();
    let button = Button::new(id)
        .small()
        .icon(icon.into())
        .tooltip(label.clone())
        .accessibility_label(label);

    if selected {
        button.primary()
    } else {
        button.outline()
    }
}

pub fn back_button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
    icon_action_button(
        id,
        gpui_kit_assets::IconName::ArrowLeft,
        label,
        IconActionTone::Quiet,
    )
}
