mod assets;
mod root;
mod state;
mod theme;
mod ui;

use std::str::FromStr;

use containerium_core::i18n;
use containerium_core::settings::AppSettings;
use gpui::Application;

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
                println!("containerium {}", containerium_core::VERSION);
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

            theme::initialize(settings.theme_mode, cx);
            theme::set_window_rounding(settings.rounded_window_corners, cx);

            root::open_main_window(settings, cx);
        });
}
