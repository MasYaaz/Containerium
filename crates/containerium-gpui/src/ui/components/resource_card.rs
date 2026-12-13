use gpui::Div;
use gpui::Hsla;
use gpui::IntoElement;
use gpui::ParentElement;
use gpui::SharedString;
use gpui::Styled;
use gpui::div;
use gpui::px;
use gpui_component::h_flex;
use gpui_component::v_flex;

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
