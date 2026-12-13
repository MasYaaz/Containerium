use gpui::prelude::FluentBuilder;
use gpui::{AnyElement, App, IntoElement, ParentElement, SharedString, Styled, Window, div, px};
use gpui_component::{IconName, StyledExt, h_flex};
use containerium_core::i18n::gettext;

use super::{back_button, detail_page_layout, toolbar_button};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailTab {
    Overview,
    Logs,
    Terminal,
    History,
    Inspect,
}

pub fn detail_tabs(
    active: DetailTab,
    tabs: &[(DetailTab, IconName, SharedString)],
    on_switch: impl Fn(DetailTab, &mut Window, &mut App) + Clone + 'static,
) -> AnyElement {
    h_flex()
        .gap(px(6.0))
        .flex_wrap()
        .children(tabs.iter().map(|(tab, icon, label)| {
            let switch = on_switch.clone();
            let tab = *tab;
            toolbar_button(
                format!("detail-tab-{tab:?}"),
                icon.clone(),
                label.clone(),
                active == tab,
            )
            .on_click(move |_, window, cx| switch(tab, window, cx))
        }))
        .into_any_element()
}

pub fn detail_header(
    title: impl Into<SharedString>,
    controls: Option<AnyElement>,
    actions: Option<AnyElement>,
    tabs: AnyElement,
    border_color: gpui::Hsla,
    surface: gpui::Hsla,
    on_back: impl Fn(&mut App) + 'static,
) -> AnyElement {
    let title = title.into();
    div()
        .w_full()
        .max_w(px(640.0))
        .gap(px(8.0))
        .p(px(10.0))
        .rounded(px(10.0))
        .border_1()
        .border_color(border_color)
        .bg(surface)
        .child(
            h_flex()
                .w_full()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .child(
                    h_flex()
                        .min_w_0()
                        .items_center()
                        .gap(px(10.0))
                        .child(
                            back_button("details-back", gettext("Back"))
                                .on_click(move |_, _, cx| on_back(cx)),
                        )
                        .child(
                            div()
                                .min_w_0()
                                .text_xl()
                                .font_semibold()
                                .text_ellipsis()
                                .child(title),
                        ),
                )
                .when_some(controls, |header, controls| {
                    header.child(
                        div()
                            .p(px(4.0))
                            .rounded(px(10.0))
                            .border_1()
                            .border_color(border_color)
                            .bg(surface)
                            .child(controls),
                    )
                }),
        )
        .when_some(actions, |header, actions| {
            header.child(
                h_flex()
                    .w_full()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .p(px(4.0))
                            .rounded(px(10.0))
                            .border_1()
                            .border_color(border_color)
                            .bg(surface)
                            .child(actions),
                    ),
            )
        })
        .child(tabs)
        .into_any_element()
}

pub fn detail_page(header: AnyElement, body: AnyElement) -> impl IntoElement {
    detail_page_layout(header, body)
}
