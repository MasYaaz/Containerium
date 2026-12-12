use gpui::Div;
use gpui::ElementId;
use gpui::Hsla;
use gpui::IntoElement;
use gpui::ParentElement;
use gpui::SharedString;
use gpui::Styled;
use gpui::div;
use gpui::prelude::*;
use gpui::px;
use gpui_component::Icon;
use gpui_component::Sizable;
use gpui_component::StyledExt;
use gpui_component::button::Button;
use gpui_component::button::ButtonVariants;
use gpui_component::h_flex;
use gpui_component::v_flex;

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

pub fn back_button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
    icon_action_button(
        id,
        gpui_kit_assets::IconName::ArrowLeft,
        label,
        IconActionTone::Quiet,
    )
}

pub fn count_badge(count: usize, color: Hsla) -> impl IntoElement {
    h_flex().when(count > 0, |badge| {
        badge
            .min_w(px(18.0))
            .h(px(18.0))
            .px(px(5.0))
            .items_center()
            .justify_center()
            .rounded(px(9.0))
            .bg(color)
            .text_color(gpui::white())
            .text_xs()
            .font_semibold()
            .child(if count > 99 {
                "99+".to_owned()
            } else {
                count.to_string()
            })
    })
}

pub fn page_shell() -> Div {
    v_flex()
        .flex_1()
        .size_full()
        .min_w_0()
        .min_h_0()
        .p(px(20.0))
        .gap(px(16.0))
}

pub fn empty_state(message: impl Into<SharedString>, muted: Hsla) -> Div {
    div()
        .flex_1()
        .flex()
        .items_center()
        .justify_center()
        .text_sm()
        .text_color(muted)
        .child(message.into())
}

pub fn page_title(title: impl Into<SharedString>) -> Div {
    div().text_xl().font_semibold().child(title.into())
}

pub fn resource_summary(
    title: impl IntoElement,
    detail: impl Into<SharedString>,
    muted: Hsla,
) -> Div {
    v_flex().flex_1().min_w_0().gap(px(2.0)).child(title).child(
        div()
            .text_xs()
            .text_color(muted)
            .overflow_hidden()
            .whitespace_nowrap()
            .text_ellipsis()
            .child(detail.into()),
    )
}

pub fn resource_actions() -> Div {
    h_flex().gap(px(6.0))
}

pub fn resource_row(border: Hsla, background: Hsla) -> Div {
    h_flex()
        .w_full()
        .h(px(62.0))
        .px(px(14.0))
        .mb(px(8.0))
        .rounded(px(8.0))
        .border_1()
        .border_color(border)
        .bg(background)
        .items_center()
        .justify_between()
        .gap(px(12.0))
}
