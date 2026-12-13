#![allow(unused_imports)]
use std::collections::HashMap;

use ashpd::desktop::file_chooser::OpenFileRequest;
use containerium_core::i18n::gettext;
use containerium_engine::dto;
use containerium_engine::opts;
use gpui::App;
use gpui::AppContext;
use gpui::Entity;
use gpui::ParentElement;
use gpui::Styled;
use gpui::Window;
use gpui::div;
use gpui::px;
use gpui_component::ActiveTheme;
use gpui_component::Sizable;
use gpui_component::StyledExt;
use gpui_component::WindowExt;
use gpui_component::button::Button;
use gpui_component::button::ButtonVariants;
use gpui_component::h_flex;
use gpui_component::input::Input;
use gpui_component::input::InputState;
use gpui_component::v_flex;

use crate::state::ClientEntity;

use crate::ui::components::form_field::labeled_input;

mod create_container;
pub use create_container::open_create_container_dialog;
mod rename_container;
pub use rename_container::open_rename_container_dialog;
mod commit_container;
pub use commit_container::open_commit_container_dialog;
mod container_copy;
pub use container_copy::open_container_copy_dialog;
