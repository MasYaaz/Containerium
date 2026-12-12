mod assets;
mod state;
mod ui;

use std::str::FromStr;

use gpui::Application;
use gpui_component::Theme;
use gpui_component::ThemeMode;
use pods_core::i18n;
use pods_core::settings::AppSettings;
use pods_core::settings::AppThemeMode;

use self::assets::Assets;

fn main() {
    let mut args = std::env::args().skip(1);
    let mut log_level = if cfg!(debug_assertions) {
        log::LevelFilter::Debug
    } else {
        log::LevelFilter::Info
    };

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-V" | "--version" => {
                println!("containerium {}", pods_core::VERSION);
                return;
            }
            "--log-level" => {
                if let Some(level) = args.next() {
                    log_level =
                        log::LevelFilter::from_str(&level).expect("Invalid --log-level value");
                }
            }
            _ => {}
        }
    }

    let _ = simplelog::TermLogger::init(
        log_level,
        simplelog::ConfigBuilder::new()
            .add_filter_ignore_str("bollard")
            .build(),
        simplelog::TerminalMode::Mixed,
        simplelog::ColorChoice::Auto,
    );

    let locale = i18n::init_locale();
    let settings = AppSettings::load();

    Application::with_platform(gpui_platform::current_platform(false))
        .with_assets(Assets)
        .run(move |cx| {
            gpui_component::init(cx);
            gpui_component::set_locale(&locale);

            let initial_theme = match settings.theme_mode {
                AppThemeMode::System => ThemeMode::from(cx.window_appearance()),
                AppThemeMode::Light => ThemeMode::Light,
                AppThemeMode::Dark => ThemeMode::Dark,
            };
            Theme::change(initial_theme, None, cx);

            ui::open_main_window(settings, cx);
        });
}
