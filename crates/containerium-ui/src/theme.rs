use containerium_core::settings::AppThemeMode;
use gpui::App;
use gpui::Window;
use gpui::px;
use gpui_component::Theme;
use gpui_component::ThemeMode;

pub(crate) fn initialize(mode: AppThemeMode, cx: &mut App) {
    match mode {
        AppThemeMode::System => Theme::change(ThemeMode::from(cx.window_appearance()), None, cx),
        AppThemeMode::Light => Theme::change(ThemeMode::Light, None, cx),
        AppThemeMode::Dark => Theme::change(ThemeMode::Dark, None, cx),
    }
}

pub(crate) fn set_window_rounding(rounded: bool, cx: &mut App) {
    gpui_component::Theme::update(cx, |theme| {
        theme.window_radius = px(if rounded { 12.0 } else { 0.0 });
    });
}

pub(crate) fn apply(mode: AppThemeMode, window: Option<&mut Window>, cx: &mut App) {
    match mode {
        AppThemeMode::System => Theme::sync_system_appearance(window, cx),
        AppThemeMode::Light => Theme::change(ThemeMode::Light, window, cx),
        AppThemeMode::Dark => Theme::change(ThemeMode::Dark, window, cx),
    }
}

pub(crate) fn sync_system_appearance(window: Option<&mut Window>, cx: &mut App) {
    Theme::sync_system_appearance(window, cx);
}
