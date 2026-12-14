use super::*;

pub fn render_settings_panel(
    settings: &containerium_core::settings::AppSettings,
    registry_input: &Entity<InputState>,
    on_save: impl Fn(&mut App) + 'static,
    on_toggle: impl Fn(&'static str, bool, &mut App) + 'static,
    on_refresh_interval: impl Fn(u64, &mut App) + 'static,
    on_start_maximized: impl Fn(bool, &mut App) + 'static,
    on_window_frame: impl Fn(containerium_core::settings::AppWindowFrameMode, &mut App) + 'static,
    on_rounded_corners: impl Fn(bool, &mut App) + 'static,
    on_apply_window: impl Fn(&mut gpui::Window, &mut App) + 'static,
    on_theme: impl Fn(containerium_core::settings::AppThemeMode, &mut gpui::Window, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    let border = cx.theme().border;
    let muted = cx.theme().muted_foreground;
    let on_toggle = std::rc::Rc::new(on_toggle);
    let on_refresh_interval = std::rc::Rc::new(on_refresh_interval);
    let on_start_maximized = std::rc::Rc::new(on_start_maximized);
    let on_window_frame = std::rc::Rc::new(on_window_frame);
    let on_rounded_corners = std::rc::Rc::new(on_rounded_corners);
    let on_apply_window = std::rc::Rc::new(on_apply_window);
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
                                        .child(gettext("Window")),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .whitespace_normal()
                                        .child(if cfg!(target_os = "linux") {
                                            gettext("Choose the system frame or macOS-style traffic light controls. Apply changes and restart Containerium to use them.")
                                        } else {
                                            gettext("The operating system controls the window frame on this platform. You can still choose whether Containerium starts maximized.")
                                        }),
                                )
                                .child({
                                    let on_start_maximized = on_start_maximized.clone();
                                    Checkbox::new("settings-window-start-maximized")
                                        .label(gettext("Open maximized at launch"))
                                        .checked(settings.is_maximized)
                                        .on_change(move |value, _, cx| {
                                            on_start_maximized(*value, cx)
                                        })
                                })
                                .child({
                                    let on_rounded_corners = on_rounded_corners.clone();
                                    Checkbox::new("settings-rounded-window-corners")
                                        .label(gettext("Round window corners"))
                                        .checked(settings.rounded_window_corners)
                                        .on_change(move |value, _, cx| {
                                            on_rounded_corners(*value, cx)
                                        })
                                })
                                .when(cfg!(target_os = "linux"), |section| {
                                    let mode = settings.window_frame_mode;
                                    let on_window_frame = on_window_frame.clone();
                                    section.child(
                                        h_flex()
                                            .flex_wrap()
                                            .gap(px(8.0))
                                            .child(
                                                Button::new("settings-window-frame-system")
                                                    .outline()
                                                    .small()
                                                    .when(
                                                        mode == containerium_core::settings::AppWindowFrameMode::System,
                                                        |button| button.primary(),
                                                    )
                                                    .label(gettext("System frame"))
                                                    .on_click({
                                                        let on_window_frame = on_window_frame.clone();
                                                        move |_, _, cx| {
                                                            on_window_frame(
                                                                containerium_core::settings::AppWindowFrameMode::System,
                                                                cx,
                                                            )
                                                        }
                                                    }),
                                            )
                                            .child(
                                                Button::new("settings-window-frame-containerium")
                                                    .outline()
                                                    .small()
                                                    .when(
                                                        mode == containerium_core::settings::AppWindowFrameMode::Containerium,
                                                        |button| button.primary(),
                                                    )
                                                    .label(gettext("macOS-style traffic lights"))
                                                    .on_click(move |_, _, cx| {
                                                        on_window_frame(
                                                            containerium_core::settings::AppWindowFrameMode::Containerium,
                                                            cx,
                                                        )
                                                    }),
                                            ),
                                    )
                                })
                                .child(
                                    h_flex()
                                        .w_full()
                                        .justify_end()
                                        .child(
                                            Button::new("settings-apply-window")
                                                .primary()
                                                .small()
                                                .icon(IconName::Check)
                                                .label(gettext("Apply"))
                                                .on_click({
                                                    let on_apply_window = on_apply_window.clone();
                                                    move |_, window, cx| on_apply_window(window, cx)
                                                }),
                                        ),
                                )
                        )
                ),
        )
        )
}
