mod button;
pub mod confirm_dialog;
mod data_table;
mod detail_chrome;
mod detail_layout;
pub(crate) mod form_field;
mod page_frame;
mod resource_card;
pub mod sidebar;
pub mod status_badge;
pub mod terminal_view;
mod window_traffic_lights;

pub use button::{
    IconActionTone, back_button, compact_icon_action_button, icon_action_button,
    icon_toolbar_button,
};
pub use data_table::property_table;
pub(crate) use detail_chrome::{DetailTab, detail_header, detail_page, detail_tabs};
pub(crate) use detail_layout::detail_page_layout;
pub(crate) use page_frame::count_badge;
pub(crate) use page_frame::scrollable_page;
pub use page_frame::{empty_state, page_shell, page_title};
pub use resource_card::{resource_actions, resource_row, resource_summary, status_transition};
pub(crate) use window_traffic_lights::traffic_light_controls;
