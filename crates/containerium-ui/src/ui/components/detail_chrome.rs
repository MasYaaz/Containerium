use containerium_core::i18n::gettext;
use gpui::prelude::FluentBuilder;
use gpui::{AnyElement, App, IntoElement, ParentElement, SharedString, Styled, Window, div, px};
use gpui_component::{IconName, StyledExt, h_flex};

use super::{back_button, detail_page_layout, icon_toolbar_button};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailTab {
    Overview,
    Logs,
    Terminal,
    Processes,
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
            icon_toolbar_button(
                format!("detail-tab-{tab:?}"),
                icon.clone(),
                label.clone(),
                active == tab,
            )
            .on_click(move |_, window, cx| switch(tab, window, cx))
        }))
        .into_any_element()
}

/// Header detail yang sama untuk semua halaman:
/// `[Back] Judul` di kiri, `tabs` + `controls` (tombol aksi halaman) di kanan pojok.
pub fn detail_header(
    title: impl Into<SharedString>,
    controls: Option<AnyElement>,
    tabs: AnyElement,
    on_back: impl Fn(&mut App) + 'static,
) -> AnyElement {
    let title = title.into();
    h_flex()
        .w_full()
        .max_w(px(640.0))
        .min_w_0()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(12.0))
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
        .child(
            h_flex()
                .flex_wrap()
                .items_center()
                .gap(px(6.0))
                .child(tabs)
                .when_some(controls, |row, controls| row.child(controls)),
        )
        .into_any_element()
}

pub fn detail_page(header: AnyElement, body: AnyElement) -> impl IntoElement {
    detail_page_layout(header, body)
}
