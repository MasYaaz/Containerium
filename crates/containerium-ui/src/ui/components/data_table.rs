use gpui::prelude::FluentBuilder;
use gpui::{App, IntoElement, ParentElement, RenderOnce, Styled, Window, div, px};
use gpui_component::ActiveTheme;
use gpui_component::description_list::DescriptionText;
use gpui_component::h_flex;
use gpui_component::v_flex;

#[derive(IntoElement, Default)]
pub struct PropertyTable {
    rows: Vec<(DescriptionText, DescriptionText)>,
}

impl PropertyTable {
    pub fn item(
        mut self,
        label: impl Into<DescriptionText>,
        value: impl Into<DescriptionText>,
        _span: usize,
    ) -> Self {
        self.rows.push((label.into(), value.into()));
        self
    }
}

impl RenderOnce for PropertyTable {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let last_row = self.rows.len().saturating_sub(1);

        v_flex()
            .w_full()
            .rounded(theme.radius)
            .border_1()
            .border_color(theme.border)
            .children(
                self.rows
                    .into_iter()
                    .enumerate()
                    .map(|(index, (label, value))| {
                        h_flex()
                            .w_full()
                            .items_stretch()
                            .when(index < last_row, |row| {
                                row.border_b_1().border_color(theme.border)
                            })
                            .child(
                                div()
                                    .w(px(128.0))
                                    .flex_shrink_0()
                                    .px(px(10.0))
                                    .py(px(7.0))
                                    .border_r_1()
                                    .border_color(theme.border)
                                    .bg(theme.tokens.description_list_label)
                                    .text_sm()
                                    .text_color(theme.description_list_label_foreground)
                                    .whitespace_normal()
                                    .child(label),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .items_start()
                                    .px(px(10.0))
                                    .py(px(7.0))
                                    .text_sm()
                                    .whitespace_normal()
                                    .child(value),
                            )
                    }),
            )
    }
}

pub fn property_table() -> PropertyTable {
    PropertyTable::default()
}
