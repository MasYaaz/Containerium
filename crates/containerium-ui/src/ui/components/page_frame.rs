use gpui::AnyElement;
use gpui::Div;
use gpui::Hsla;
use gpui::InteractiveElement;
use gpui::IntoElement;
use gpui::ParentElement;
use gpui::SharedString;
use gpui::Styled;
use gpui::div;
use gpui::prelude::FluentBuilder;
use gpui::px;
use gpui_component::StyledExt;
use gpui_component::scroll::ScrollableElement;
use gpui_component::v_flex;

pub fn page_shell() -> Div {
    v_flex()
        .flex_1()
        .size_full()
        .min_w_0()
        .min_h_0()
        .p(px(20.0))
        .gap(px(16.0))
}

/// Page layout with a stationary header and a single page-level scroll area.
pub fn scrollable_page(header: AnyElement, body: AnyElement) -> impl IntoElement {
    v_flex()
        .flex_1()
        .size_full()
        .min_w_0()
        .min_h_0()
        .child(
            div()
                .w_full()
                .flex_none()
                .px(px(20.0))
                .pt(px(20.0))
                .child(header),
        )
        .child(
            div()
                .id("page-content-scroll")
                .flex_1()
                .min_w_0()
                .min_h_0()
                .w_full()
                .overflow_y_scrollbar()
                .px(px(20.0))
                .pb(px(20.0))
                .child(body),
        )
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

pub fn count_badge(count: usize, color: Hsla) -> impl IntoElement {
    use gpui::ParentElement;
    use gpui::Styled;
    use gpui_component::h_flex;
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
