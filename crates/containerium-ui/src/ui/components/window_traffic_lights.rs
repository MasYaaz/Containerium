use gpui::prelude::*;
use gpui::{App, IntoElement, MouseButton, ParentElement, Styled, Window, div, px, rgb};
use gpui_component::h_flex;

pub fn traffic_light_controls() -> impl IntoElement {
    h_flex()
        .items_center()
        .gap(px(8.0))
        .child(traffic_light("window-close", rgb(0xff_5f57), |window| {
            window.remove_window();
        }))
        .child(traffic_light(
            "window-minimize",
            rgb(0xfe_bc_2e),
            |window| {
                window.minimize_window();
            },
        ))
        .child(traffic_light("window-zoom", rgb(0x28_c8_40), |window| {
            window.zoom_window();
        }))
}

fn traffic_light(
    id: &'static str,
    color: gpui::Rgba,
    action: impl Fn(&mut Window) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .size(px(12.0))
        .rounded_full()
        .bg(color)
        .on_mouse_down(MouseButton::Left, |_, window, cx| {
            window.prevent_default();
            cx.stop_propagation();
        })
        .on_click(move |_, window, cx: &mut App| {
            cx.stop_propagation();
            action(window);
        })
}
