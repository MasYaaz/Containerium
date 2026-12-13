use gpui::Entity;
use gpui::ParentElement;
use gpui::Styled;
use gpui_component::StyledExt;
use gpui_component::input::Input;
use gpui_component::input::InputState;
use gpui_component::v_flex;

pub(crate) fn labeled_input(label: String, input: &Entity<InputState>) -> impl gpui::IntoElement {
    v_flex()
        .gap(gpui::px(4.0))
        .child(gpui::div().text_sm().font_semibold().child(label))
        .child(Input::new(input))
}
