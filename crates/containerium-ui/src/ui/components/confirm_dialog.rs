use containerium_core::i18n::gettext;
use gpui::App;
use gpui::ParentElement;
use gpui::Styled;
use gpui::Window;
use gpui::div;
use gpui::px;
use gpui_component::WindowExt;
use gpui_component::button::Button;
use gpui_component::button::ButtonVariants;
use gpui_component::h_flex;

pub fn open_prune_confirm_dialog(
    title: String,
    message: String,
    on_confirm: impl Fn(&mut App) + Clone + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    open_confirm_dialog(title, message, gettext("Prune"), on_confirm, window, cx);
}

pub fn open_confirm_dialog(
    title: String,
    message: String,
    confirm_label: String,
    on_confirm: impl Fn(&mut App) + Clone + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    window.open_dialog(cx, move |dialog, _window, _cx| {
        let on_confirm = on_confirm.clone();
        let confirm_label = confirm_label.clone();
        dialog
            .title(title.clone())
            .child(div().text_sm().child(message.clone()))
            .footer(
                h_flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(
                        Button::new("cancel-action-confirm")
                            .label(gettext("Cancel"))
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .child(
                        Button::new("confirm-action-confirm")
                            .danger()
                            .label(confirm_label)
                            .on_click(move |_, window, cx| {
                                on_confirm(cx);
                                window.close_dialog(cx);
                            }),
                    ),
            )
    });
}
