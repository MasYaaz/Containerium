use gpui::IntoElement;
use gpui_component::sidebar::Sidebar;
use gpui_component::sidebar::SidebarCollapsible;
use gpui_component::sidebar::SidebarGroup;
use gpui_component::sidebar::SidebarMenu;
use pods_core::i18n::gettext;

pub fn sidebar(
    collapsed: bool,
    resources: SidebarMenu,
    connections: SidebarMenu,
    footer: impl IntoElement,
) -> impl IntoElement {
    Sidebar::new("containerium-sidebar")
        .collapsible(SidebarCollapsible::Icon)
        .collapsed(collapsed)
        .child(SidebarGroup::new(gettext("Resources")).child(resources))
        .child(SidebarGroup::new(gettext("Connections")).child(connections))
        .footer(footer)
}
