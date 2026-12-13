use gpui::{AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, div, px};
use gpui_component::scroll::ScrollableElement;

use super::page_shell;

/// Shared frame for resource detail pages: a centered header and a page-level
/// scroll viewport with its content aligned to the same width.
pub(crate) fn detail_page_layout(header: AnyElement, body: AnyElement) -> impl IntoElement {
    page_shell()
        .pr(px(0.0))
        .child(
            div()
                .w_full()
                .pr(px(20.0))
                .flex()
                .justify_center()
                .child(header),
        )
        .child(
            div()
                .id("details-content-scroll")
                .flex_1()
                .min_h_0()
                .w_full()
                .overflow_y_scrollbar()
                .child(
                    div()
                        .w_full()
                        .pr(px(20.0))
                        .flex()
                        .justify_center()
                        .child(div().w_full().max_w(px(640.0)).child(body)),
                ),
        )
}
