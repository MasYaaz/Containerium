use gpui::{
    App, Hsla, IntoElement, ParentElement, RenderOnce, SharedString, StyleRefinement, Styled,
    Window, div, px,
};
use gpui_component::ActiveTheme;

#[derive(Clone, Copy)]
pub enum StatusBadgeTone {
    Success,
    Warning,
    Danger,
    Info,
    Neutral,
}

impl StatusBadgeTone {
    fn color(self, cx: &App) -> Hsla {
        let theme = cx.theme();
        match self {
            StatusBadgeTone::Success => theme.success,
            StatusBadgeTone::Warning => theme.warning,
            StatusBadgeTone::Danger => theme.danger,
            StatusBadgeTone::Info => theme.info,
            StatusBadgeTone::Neutral => theme.muted_foreground,
        }
    }
}

const PILL_RADIUS: f32 = 999.0;

/// Compact pill badge with a colored indicator dot.
#[derive(IntoElement)]
pub struct StatusBadge {
    style: StyleRefinement,
    label: SharedString,
    tone: StatusBadgeTone,
}

impl Styled for StatusBadge {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for StatusBadge {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.tone.color(cx);
        div()
            .flex()
            .items_center()
            .gap(px(5.0))
            .px(px(8.0))
            .py(px(2.0))
            .rounded(px(PILL_RADIUS))
            .border_1()
            .border_color(color.opacity(0.35))
            .bg(color.opacity(0.12))
            .text_xs()
            .text_color(color)
            .child(div().size(px(6.0)).rounded(px(PILL_RADIUS)).bg(color))
            .child(self.label)
    }
}

pub fn status_badge(label: impl Into<SharedString>, tone: StatusBadgeTone) -> StatusBadge {
    StatusBadge {
        style: StyleRefinement::default(),
        label: label.into(),
        tone,
    }
}
