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

fn file_uri_to_path(uri: &str) -> String {
    let raw = uri.strip_prefix("file://").unwrap_or(uri);
    let mut bytes = Vec::with_capacity(raw.len());
    let raw_bytes = raw.as_bytes();
    let mut i = 0;
    while i < raw_bytes.len() {
        if raw_bytes[i] == b'%'
            && i + 2 < raw_bytes.len()
            && let Ok(hex) = std::str::from_utf8(&raw_bytes[i + 1..i + 3])
            && let Ok(val) = u8::from_str_radix(hex, 16)
        {
            bytes.push(val);
            i += 3;
            continue;
        }
        bytes.push(raw_bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&bytes).into_owned()
}
mod pull_image;
pub use pull_image::open_pull_image_dialog;
mod build_image;
pub use build_image::open_build_image_dialog;
mod image_tag;
pub use image_tag::open_image_tag_dialog;
mod image_untag;
pub use image_untag::open_image_untag_dialog;
mod push_image;
pub use push_image::open_push_image_dialog;
