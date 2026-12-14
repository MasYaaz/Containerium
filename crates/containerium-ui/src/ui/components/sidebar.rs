use std::rc::Rc;

use containerium_core::i18n::gettext;
use gpui::{App, IntoElement, ParentElement, SharedString, Styled, Window, px};
use gpui_component::ActiveTheme;
use gpui_component::IconName;
use gpui_component::Sizable;
use gpui_component::button::Button;
use gpui_component::button::ButtonVariants;
use gpui_component::h_flex;
use gpui_component::sidebar::{
    Sidebar, SidebarCollapsible, SidebarGroup, SidebarMenu, SidebarMenuItem, SidebarToggleButton,
};
use gpui_component::v_flex;

use super::count_badge;

type SidebarHandler = Rc<dyn Fn(&mut Window, &mut App)>;

pub struct SidebarItem {
    id: SharedString,
    label: SharedString,
    icon: IconName,
    active: bool,
    badge: Option<usize>,
    on_click: SidebarHandler,
}

impl SidebarItem {
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        icon: IconName,
        active: bool,
        badge: Option<usize>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon,
            active,
            badge,
            on_click: Rc::new(on_click),
        }
    }
}

pub struct SidebarConnection {
    id: SharedString,
    name: SharedString,
    active: bool,
    on_connect: SidebarHandler,
    on_edit: SidebarHandler,
    on_remove: SidebarHandler,
}

impl SidebarConnection {
    pub fn new(
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        active: bool,
        on_connect: impl Fn(&mut Window, &mut App) + 'static,
        on_edit: impl Fn(&mut Window, &mut App) + 'static,
        on_remove: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            active,
            on_connect: Rc::new(on_connect),
            on_edit: Rc::new(on_edit),
            on_remove: Rc::new(on_remove),
        }
    }
}

pub struct SidebarFooterAction {
    id: SharedString,
    label: SharedString,
    icon: IconName,
    primary: bool,
    on_click: SidebarHandler,
}

impl SidebarFooterAction {
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        icon: IconName,
        primary: bool,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon,
            primary,
            on_click: Rc::new(on_click),
        }
    }
}

pub fn sidebar(
    collapsed: bool,
    resources: Vec<SidebarItem>,
    connections: Vec<SidebarConnection>,
    footer_actions: Vec<SidebarFooterAction>,
) -> impl IntoElement {
    let resources = resources
        .into_iter()
        .fold(SidebarMenu::new(), |menu, item| {
            let click = item.on_click.clone();
            let mut button = SidebarMenuItem::new(item.label)
                .id(item.id)
                .icon(item.icon)
                .active(item.active);
            if let Some(count) = item.badge.filter(|count| *count > 0) {
                button = button.suffix(move |_, cx| count_badge(count, cx.theme().red));
            }
            menu.child(button.on_click(move |_, window, cx| click(window, cx)))
        });

    let connections = connections
        .into_iter()
        .fold(SidebarMenu::new(), |menu, connection| {
            let connect = connection.on_connect.clone();
            let edit = connection.on_edit.clone();
            let remove = connection.on_remove.clone();
            let id = connection.id.clone();
            let name = connection.name.clone();
            let item = SidebarMenuItem::new(name)
                .id(id.clone())
                .icon(IconName::Network)
                .active(connection.active)
                .suffix(move |_, _| {
                    let edit = edit.clone();
                    let remove = remove.clone();
                    h_flex()
                        .gap(px(3.0))
                        .child(
                            Button::new(format!("edit-connection-{id}"))
                                .ghost()
                                .xsmall()
                                .icon(IconName::Settings2)
                                .accessibility_label(gettext("Edit connection"))
                                .on_click(move |_, window, cx| {
                                    cx.stop_propagation();
                                    edit(window, cx);
                                }),
                        )
                        .child(
                            Button::new(format!("remove-connection-{id}"))
                                .ghost()
                                .xsmall()
                                .icon(gpui_kit_assets::IconName::Trash)
                                .accessibility_label(gettext("Remove connection"))
                                .on_click(move |_, window, cx| {
                                    cx.stop_propagation();
                                    remove(window, cx);
                                }),
                        )
                })
                .on_click(move |_, window, cx| connect(window, cx));
            menu.child(item)
        });

    let footer_buttons = footer_actions
        .into_iter()
        .map(|action| {
            let click = action.on_click.clone();
            let mut button = Button::new(action.id)
                .xsmall()
                .icon(action.icon)
                .tooltip(action.label.clone())
                .accessibility_label(action.label.clone())
                .on_click(move |_, window, cx| click(window, cx));
            if collapsed {
                button = button.w(px(28.0)).h(px(28.0));
                if action.primary {
                    button = button.outline();
                } else {
                    button = button.ghost();
                }
            } else if action.primary {
                button = button.outline().flex_1().label(action.label);
            } else {
                button = button.ghost().label(action.label);
            }
            button
        })
        .collect::<Vec<_>>();
    let footer = if collapsed {
        v_flex()
            .w_full()
            .items_center()
            .gap(px(6.0))
            .children(footer_buttons)
    } else {
        h_flex().w_full().gap(px(6.0)).children(footer_buttons)
    };

    let sidebar = Sidebar::new("containerium-sidebar")
        .collapsible(SidebarCollapsible::Icon)
        .collapsed(collapsed)
        .child(SidebarGroup::new(gettext("Resources")).child(resources));
    let sidebar = if collapsed {
        sidebar
    } else {
        sidebar.child(SidebarGroup::new(gettext("Connections")).child(connections))
    };
    sidebar.footer(footer)
}

pub fn sidebar_with_header(
    collapsed: bool,
    border_color: gpui::Hsla,
    background: gpui::Hsla,
    on_toggle: impl Fn(&mut Window, &mut App) + 'static,
    resources: Vec<SidebarItem>,
    connections: Vec<SidebarConnection>,
    footer_actions: Vec<SidebarFooterAction>,
) -> impl IntoElement {
    let width = if collapsed { px(48.0) } else { px(255.0) };
    v_flex()
        .w(width)
        .h_full()
        .flex_shrink_0()
        .child(sidebar_header(
            collapsed,
            border_color,
            background,
            on_toggle,
        ))
        .child(v_flex().flex_1().min_h_0().w_full().child(sidebar(
            collapsed,
            resources,
            connections,
            footer_actions,
        )))
}

pub fn sidebar_header(
    collapsed: bool,
    border_color: gpui::Hsla,
    background: gpui::Hsla,
    on_toggle: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let width = if collapsed { px(48.0) } else { px(255.0) };
    h_flex()
        .w(width)
        .h(px(40.0))
        .flex_shrink_0()
        .items_center()
        .px(px(12.0))
        .border_r_1()
        .border_color(border_color)
        .bg(background)
        .child(
            SidebarToggleButton::new()
                .collapsed(collapsed)
                .accessibility_label(gettext("Toggle Sidebar"))
                .on_click(move |_, window, cx| on_toggle(window, cx)),
        )
}
