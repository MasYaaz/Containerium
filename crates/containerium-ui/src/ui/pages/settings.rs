use super::*;

pub fn render_settings_panel(
    settings: &containerium_core::settings::AppSettings,
    registry_input: &Entity<InputState>,
    on_save: impl Fn(&mut App) + 'static,
    on_toggle: impl Fn(&'static str, bool, &mut App) + 'static,
    on_refresh_interval: impl Fn(u64, &mut App) + 'static,
    on_theme: impl Fn(containerium_core::settings::AppThemeMode, &mut gpui::Window, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    let border = cx.theme().border;
    let muted = cx.theme().muted_foreground;
    let on_toggle = std::rc::Rc::new(on_toggle);
    let on_refresh_interval = std::rc::Rc::new(on_refresh_interval);
    let on_theme = std::rc::Rc::new(on_theme);

    page_shell()
        .pr(px(0.0))
        .child(
            div()
                .w_full()
                .pr(px(20.0))
                .flex()
                .justify_center()
                .child(
                    v_flex()
                        .w_full()
                        .max_w(px(960.0))
                        .flex_none()
                        .gap(px(4.0))
                        .child(page_title(gettext("Settings")))
                        .child(
                            div()
                                .text_xs()
                                .text_color(muted)
                                .child(gettext("Configure application preferences")),
                        ),
                ),
        )
        .child(
            div()
                .id("settings-content-scroll")
                .flex_1()
                .min_h_0()
                .min_w_0()
                .w_full()
                .overflow_y_scrollbar()
                .child(
                    div()
                        .w_full()
                        .pr(px(20.0))
                        .flex()
                        .justify_center()
                        .child(
                            v_flex()
                                .w_full()
                                .max_w(px(960.0))
                                .min_w_0()
                                .pb(px(16.0))
                                .gap(px(12.0))
                        .child(
                            v_flex()
                                .w_full()
                                .min_w_0()
                                .gap(px(10.0))
                                .p(px(16.0))
                                .rounded(px(10.0))
                                .border_1()
                                .border_color(border)
                                .child(div().font_semibold().text_sm().child(gettext("Appearance")))
                                .child(
                                    div()
                                        .w_full()
                                        .min_w_0()
                                        .whitespace_normal()
                                        .text_xs()
                                        .text_color(muted)
                                        .child(gettext(
                                            "Choose a light or dark appearance, or follow the system setting.",
                                        )),
                                )
                                .child({
                                    let mode = settings.theme_mode;
                                    h_flex()
                                        .w_full()
                                        .min_w_0()
                                        .flex_wrap()
                                        .gap(px(8.0))
                                        .child(
                                            Button::new("settings-theme-system")
                                                .outline()
                                                .when(
                                                    mode == containerium_core::settings::AppThemeMode::System,
                                                    |button| button.primary(),
                                                )
                                                .label(gettext("System"))
                                                .on_click({
                                                    let on_theme = on_theme.clone();
                                                    move |_, window, cx| {
                                                        on_theme(
                                                            containerium_core::settings::AppThemeMode::System,
                                                            window,
                                                            cx,
                                                        )
                                                    }
                                                }),
                                        )
                                        .child(
                                            Button::new("settings-theme-light")
                                                .outline()
                                                .when(
                                                    mode == containerium_core::settings::AppThemeMode::Light,
                                                    |button| button.primary(),
                                                )
                                                .label(gettext("Light"))
                                                .on_click({
                                                    let on_theme = on_theme.clone();
                                                    move |_, window, cx| {
                                                        on_theme(
                                                            containerium_core::settings::AppThemeMode::Light,
                                                            window,
                                                            cx,
                                                        )
                                                    }
                                                }),
                                        )
                                        .child(
                                            Button::new("settings-theme-dark")
                                                .outline()
                                                .when(
                                                    mode == containerium_core::settings::AppThemeMode::Dark,
                                                    |button| button.primary(),
                                                )
                                                .label(gettext("Dark"))
                                                .on_click(move |_, window, cx| {
                                                    on_theme(
                                                        containerium_core::settings::AppThemeMode::Dark,
                                                        window,
                                                        cx,
                                                    )
                                                }),
                                        )
                                }),
                        )
                        .child(
                            v_flex()
                                .w_full()
                                .min_w_0()
                                .gap(px(10.0))
                                .p(px(16.0))
                                .rounded(px(10.0))
                                .border_1()
                                .border_color(border)
                                .child(
                                    div()
                                        .font_semibold()
                                        .text_sm()
                                        .child(gettext("Image search registries")),
                                )
                                .child(
                                    div()
                                        .w_full()
                                        .min_w_0()
                                        .whitespace_normal()
                                        .text_xs()
                                        .text_color(muted)
                                        .child(gettext(
                                            "Enter registry host names separated by commas. Podman searches each registry; Docker Engine searches Docker Hub.",
                                        )),
                                )
                                .child(
                                    div()
                                        .w_full()
                                        .min_w_0()
                                        .child(Input::new(registry_input).small()),
                                )
                                .child(
                                    h_flex()
                                        .w_full()
                                        .min_w_0()
                                        .justify_end()
                                        .child(
                                            Button::new("save-image-search-registries")
                                                .primary()
                                                .small()
                                                .icon(IconName::Check)
                                                .label(gettext("Save"))
                                                .on_click(move |_, _, cx| on_save(cx)),
                                        ),
                                ),
                        )
                        .child(
                            v_flex()
                                .w_full()
                                .min_w_0()
                                .gap(px(10.0))
                                .p(px(16.0))
                                .rounded(px(10.0))
                                .border_1()
                                .border_color(border)
                                .child(div().font_semibold().text_sm().child(gettext("Logs")))
                                .child({
                                    let on_toggle = on_toggle.clone();
                                    Checkbox::new("settings-log-timestamps")
                                        .label(gettext("Show timestamps by default"))
                                        .checked(settings.show_log_timestamps)
                                        .on_change(move |value, _, cx| {
                                            on_toggle("show_log_timestamps", *value, cx)
                                        })
                                }),
                        )
                        .child(
                            v_flex()
                                .w_full()
                                .min_w_0()
                                .gap(px(10.0))
                                .p(px(16.0))
                                .rounded(px(10.0))
                                .border_1()
                                .border_color(border)
                                .child(
                                    div()
                                        .font_semibold()
                                        .text_sm()
                                        .child(gettext("Resource updates")),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .whitespace_normal()
                                        .child(gettext(
                                            "Choose how often container status and resource usage are refreshed.",
                                        )),
                                )
                                .child({
                                    let interval = settings.resource_refresh_interval_secs;
                                    let on_refresh_interval = on_refresh_interval.clone();
                                    h_flex()
                                        .flex_wrap()
                                        .gap(px(8.0))
                                        .children([2_u64, 5, 10].into_iter().map(|seconds| {
                                            let on_refresh_interval = on_refresh_interval.clone();
                                            Button::new(("settings-refresh-interval", seconds))
                                                .outline()
                                                .small()
                                                .when(interval == seconds, |button| button.primary())
                                                .label(gettext(match seconds {
                                                    2 => "Every 2 seconds",
                                                    5 => "Every 5 seconds",
                                                    _ => "Every 10 seconds",
                                                }))
                                                .on_click(move |_, _, cx| {
                                                    on_refresh_interval(seconds, cx)
                                                })
                                        }))
                                })
                        )
                ),
        )
        )
}
