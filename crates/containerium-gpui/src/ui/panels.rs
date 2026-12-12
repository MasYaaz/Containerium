use std::collections::HashMap;

use gpui::App;
use gpui::ClipboardItem;
use gpui::Entity;
use gpui::IntoElement;
use gpui::ParentElement;
use gpui::Render;
use gpui::SharedString;
use gpui::StatefulInteractiveElement;
use gpui::Styled;
use gpui::div;
use gpui::prelude::*;
use gpui::px;
use gpui_component::ActiveTheme;
use gpui_component::IconName;
use gpui_component::Sizable;
use gpui_component::StyledExt;
use gpui_component::button::Button;
use gpui_component::button::ButtonVariants;
use gpui_component::checkbox::Checkbox;
use gpui_component::description_list::DescriptionList;
use gpui_component::h_flex;
use gpui_component::input::Input;
use gpui_component::input::InputState;
use gpui_component::progress::Progress;
use gpui_component::scroll::ScrollableElement;
use gpui_component::spinner::Spinner;
use gpui_component::tag::Tag;
use gpui_component::v_flex;
use gpui_component::v_virtual_list;
use pods_core::domain::ActionState;
use pods_core::domain::ContainerStatus;
use pods_core::domain::PodStatus;
use pods_core::i18n::gettext;
use pods_engine::dto;
use pods_engine::opts;

use crate::state::ClientEntity;

use super::dialogs;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelTab {
    Containers,
    Pods,
    Images,
    ImageSearch,
    Volumes,
    Actions,
    Info,
    Settings,
}

pub fn render_image_search_panel(
    client: Entity<ClientEntity>,
    registries: &[String],
    search_input: &Entity<InputState>,
    cx: &App,
) -> impl IntoElement {
    let results: Vec<(String, String, String, u64, bool)> = client
        .read(cx)
        .image_search_results()
        .iter()
        .filter_map(|item| {
            item.name.clone().map(|name| {
                (
                    name,
                    item.index.clone().unwrap_or_default(),
                    item.description.clone().unwrap_or_default(),
                    item.stars,
                    item.is_official,
                )
            })
        })
        .collect();
    let muted = cx.theme().muted_foreground;
    let border = cx.theme().border;
    let secondary = cx.theme().secondary;
    let query = search_input.read(cx).value().trim().to_owned();
    let registries = registries.to_vec();
    let search_client = client.clone();
    v_flex()
        .flex_1()
        .min_h_0()
        .size_full()
        .min_w_0()
        .p(px(20.0))
        .gap(px(14.0))
        .child(
            h_flex()
                .w_full()
                .min_w_0()
                .flex_wrap()
                .justify_between()
                .items_start()
                .gap(px(10.0))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap(px(3.0))
                        .child(
                            div()
                                .text_xl()
                                .font_semibold()
                                .child(gettext("Search Images")),
                        )
                        .child(div().text_xs().text_color(muted).child(gettext(
                            "Search Docker Hub and the registries configured in Settings",
                        ))),
                )
                .child(
                    h_flex()
                        .flex_1()
                        .min_w_0()
                        .justify_end()
                        .gap(px(8.0))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .max_w(px(300.0))
                                .child(Input::new(search_input).small()),
                        )
                        .child(
                            Button::new("search-registry-images")
                                .primary()
                                .small()
                                .icon(IconName::Search)
                                .label(gettext("Search"))
                                .on_click(move |_, _, cx| {
                                    if !query.is_empty() {
                                        search_client.update(cx, |client, cx| {
                                            client.search_images(
                                                query.clone(),
                                                registries.clone(),
                                                cx,
                                            )
                                        });
                                    }
                                }),
                        ),
                ),
        )
        .child(if results.is_empty() {
            div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_sm()
                .text_color(muted)
                .child(gettext("Search for an image to see registry results"))
                .into_any_element()
        } else {
            let client_for_list = client.clone();
            div()
                .id("image-search-results-scroll")
                .flex_1()
                .min_h_0()
                .min_w_0()
                .overflow_y_scrollbar()
                .child(
                    v_flex()
                        .w_full()
                        .gap(px(8.0))
                        .children(results.iter().enumerate().map(
                            move |(ix, (name, registry, description, stars, official))| {
                                let name = name.clone();
                                let registry = registry.clone();
                                let description = description.clone();
                                let title = if *official {
                                    format!("{name} · {}", gettext("Official"))
                                } else {
                                    name.clone()
                                };
                                let pull_name = if registry.is_empty()
                                    || name.starts_with(&format!("{registry}/"))
                                {
                                    name.clone()
                                } else {
                                    format!("{registry}/{name}")
                                };
                                let reference_label = if registry.is_empty() {
                                    name.clone()
                                } else {
                                    pull_name.clone()
                                };
                                let client = client_for_list.clone();
                                h_flex()
                                    .w_full()
                                    .h(px(74.0))
                                    .px(px(14.0))
                                    .gap(px(12.0))
                                    .rounded(px(8.0))
                                    .border_1()
                                    .border_color(border)
                                    .bg(secondary)
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        v_flex()
                                            .flex_1()
                                            .min_w_0()
                                            .gap(px(3.0))
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_semibold()
                                                    .child(SharedString::from(title)),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(muted)
                                                    .child(SharedString::from(reference_label)),
                                            )
                                            .child(div().text_xs().text_color(muted).child(
                                                SharedString::from(format!(
                                                    "{description} · {stars} {}",
                                                    gettext("stars")
                                                )),
                                            )),
                                    )
                                    .child(
                                        Button::new(("pull-search-result", ix))
                                            .primary()
                                            .xsmall()
                                            .icon(IconName::ArrowDown)
                                            .tooltip(format!("{} {pull_name}", gettext("Pull")))
                                            .accessibility_label(gettext("Pull image"))
                                            .on_click(move |_, _, cx| {
                                                client.update(cx, |client, cx| {
                                                    client.pull_image(
                                                        opts::ImagePullOpts {
                                                            reference: pull_name.clone(),
                                                        },
                                                        cx,
                                                    )
                                                })
                                            }),
                                    )
                            },
                        )),
                )
                .into_any_element()
        })
}

pub fn render_settings_panel(
    settings: &pods_core::settings::AppSettings,
    registry_input: &Entity<InputState>,
    on_save: impl Fn(&mut App) + 'static,
    on_toggle: impl Fn(&'static str, bool, &mut App) + 'static,
    on_theme: impl Fn(pods_core::settings::AppThemeMode, &mut gpui::Window, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    let border = cx.theme().border;
    let muted = cx.theme().muted_foreground;
    let on_toggle = std::rc::Rc::new(on_toggle);
    let on_theme = std::rc::Rc::new(on_theme);

    v_flex()
        .flex_1()
        .size_full()
        .min_w_0()
        .min_h_0()
        .p(px(16.0))
        .gap(px(12.0))
        .child(
            v_flex()
                .flex_none()
                .gap(px(4.0))
                .child(div().text_lg().font_semibold().child(gettext("Settings")))
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child(gettext("Configure application preferences")),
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
                    v_flex()
                        .w_full()
                        .min_w_0()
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
                                                    mode == pods_core::settings::AppThemeMode::System,
                                                    |button| button.primary(),
                                                )
                                                .label(gettext("System"))
                                                .on_click({
                                                    let on_theme = on_theme.clone();
                                                    move |_, window, cx| {
                                                        on_theme(
                                                            pods_core::settings::AppThemeMode::System,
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
                                                    mode == pods_core::settings::AppThemeMode::Light,
                                                    |button| button.primary(),
                                                )
                                                .label(gettext("Light"))
                                                .on_click({
                                                    let on_theme = on_theme.clone();
                                                    move |_, window, cx| {
                                                        on_theme(
                                                            pods_core::settings::AppThemeMode::Light,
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
                                                    mode == pods_core::settings::AppThemeMode::Dark,
                                                    |button| button.primary(),
                                                )
                                                .label(gettext("Dark"))
                                                .on_click(move |_, window, cx| {
                                                    on_theme(
                                                        pods_core::settings::AppThemeMode::Dark,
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
                                .child(div().font_semibold().text_sm().child(gettext("General")))
                                .child({
                                    let on_toggle = on_toggle.clone();
                                    Checkbox::new("settings-prune-all-images")
                                        .label(gettext("Prune all images"))
                                        .checked(settings.prune_all_images)
                                        .on_change(move |value, _, cx| {
                                            on_toggle("prune_all_images", *value, cx)
                                        })
                                })
                                .child({
                                    let on_toggle = on_toggle.clone();
                                    Checkbox::new("settings-prune-external-images")
                                        .label(gettext("Prune external images"))
                                        .checked(settings.prune_external_images)
                                        .on_change(move |value, _, cx| {
                                            on_toggle("prune_external_images", *value, cx)
                                        })
                                })
                                .child({
                                    let on_toggle = on_toggle.clone();
                                    Checkbox::new("settings-log-timestamps")
                                        .label(gettext("Show timestamps in logs"))
                                        .checked(settings.show_log_timestamps)
                                        .on_change(move |value, _, cx| {
                                            on_toggle("show_log_timestamps", *value, cx)
                                        })
                                })
                                .child({
                                    let on_toggle = on_toggle.clone();
                                    Checkbox::new("settings-search-regex")
                                        .label(gettext("Use regular expressions in search"))
                                        .checked(settings.search_regex || settings.search_use_regex)
                                        .on_change(move |value, _, cx| {
                                            on_toggle("search_regex", *value, cx)
                                        })
                                })
                                .child({
                                    let on_toggle = on_toggle.clone();
                                    Checkbox::new("settings-search-case-sensitive")
                                        .label(gettext("Case-sensitive search"))
                                        .checked(settings.search_case_sensitive)
                                        .on_change(move |value, _, cx| {
                                            on_toggle("search_case_sensitive", *value, cx)
                                        })
                                })
                                .child({
                                    Checkbox::new("settings-search-whole-word")
                                        .label(gettext("Match whole words"))
                                        .checked(settings.search_whole_word)
                                        .on_change(move |value, _, cx| {
                                            on_toggle("search_whole_word", *value, cx)
                                        })
                                }),
                        ),
                ),
        )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectedItem {
    None,
    Container(String),
    Pod(String),
    Image(String),
    Volume(String),
}

pub fn short_id(id: &str) -> &str {
    id.get(..12).unwrap_or(id)
}

pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GiB", b / GB)
    } else if b >= MB {
        format!("{:.1} MiB", b / MB)
    } else if b >= KB {
        format!("{:.0} KiB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

pub fn container_status_tag(status: ContainerStatus) -> Tag {
    let label = match status {
        ContainerStatus::Running => gettext("Menyala"),
        ContainerStatus::Dead | ContainerStatus::Exited | ContainerStatus::Stopped => {
            gettext("Mati")
        }
        _ => status.to_string(),
    };
    match status {
        ContainerStatus::Running => Tag::success().small().child(label),
        ContainerStatus::Paused => Tag::warning().small().child(label),
        ContainerStatus::Dead | ContainerStatus::Exited | ContainerStatus::Stopped => {
            Tag::danger().small().child(label)
        }
        _ if status.is_transition() => Tag::info().small().child(label),
        _ => Tag::secondary().small().child(label),
    }
}

pub fn pod_status_tag(status: PodStatus) -> Tag {
    let label = status.to_string();
    match status {
        PodStatus::Running => Tag::success().small().child(label),
        PodStatus::Paused | PodStatus::Degraded => Tag::warning().small().child(label),
        PodStatus::Dead | PodStatus::Error | PodStatus::Exited => {
            Tag::danger().small().child(label)
        }
        _ if status.is_transition() => Tag::info().small().child(label),
        _ => Tag::secondary().small().child(label),
    }
}

pub fn container_summary(c: &dto::Container) -> &dto::ContainerSummary {
    match c {
        dto::Container::Summary(s) => s,
        dto::Container::Inspection(i) => &i.summary,
    }
}

struct ContainerRowItem {
    id: String,
    name: String,
    image: String,
    status: ContainerStatus,
    pod: Option<String>,
}

fn render_container_grid<V: Render>(
    view: Entity<V>,
    client: Entity<ClientEntity>,
    metrics: HashMap<String, dto::ContainerStats>,
    network_rates: HashMap<String, (u64, u64)>,
    items: Vec<ContainerRowItem>,
    on_select: impl Fn(SelectedItem, &mut App) + Clone + 'static,
    border_color: gpui::Hsla,
    muted_fg: gpui::Hsla,
    secondary_bg: gpui::Hsla,
) -> impl IntoElement {
    let rows = items.len().div_ceil(2);
    let sizes = vec![gpui::size(px(0.0), px(210.0)); rows];
    v_virtual_list(
        view,
        "containers-grid",
        sizes.into(),
        move |_this, visible, _window, _cx| {
            visible
                .map(|row_ix| {
                    let tile = |ix: usize| {
                        let item = &items[ix];
                        let id = item.id.clone();
                        let name = item.name.clone();
                        let image = item.image.clone();
                        let status = item.status;
                        let pod = item.pod.clone();
                        let stats = metrics.get(&id).cloned();
                        let rates = network_rates.get(&id).copied();
                        let select = on_select.clone();
                        let select_id = id.clone();
                        let client = client.clone();
                        let rename_client = client.clone();
                        let rename_id = id.clone();
                        let rename_name = name.clone();
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .h(px(198.0))
                            .p(px(14.0))
                            .gap(px(9.0))
                            .rounded(px(12.0))
                            .border_1()
                            .border_color(border_color)
                            .bg(secondary_bg)
                            .id(("container-card", ix))
                            .on_click(move |_, _, cx| {
                                select(SelectedItem::Container(select_id.clone()), cx);
                            })
                            .child(
                                h_flex()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(6.0))
                                    .child(
                                        h_flex()
                                            .flex_1()
                                            .min_w_0()
                                            .gap(px(8.0))
                                            .items_center()
                                            .child(
                                                gpui_component::Icon::new(IconName::HardDrive)
                                                    .size_4()
                                                    .text_color(muted_fg),
                                            )
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .text_sm()
                                                    .font_semibold()
                                                    .child(SharedString::from(name.clone())),
                                            ),
                                    )
                                    .child(
                                        h_flex()
                                            .gap(px(4.0))
                                            .items_center()
                                            .child(container_status_tag(status))
                                            .child(
                                                Button::new(("edit-grid-container", ix))
                                                    .ghost()
                                                    .xsmall()
                                                    .icon(IconName::Settings2)
                                                    .tooltip(gettext("Rename container"))
                                                    .accessibility_label(gettext(
                                                        "Rename container",
                                                    ))
                                                    .on_click(move |_, window, cx| {
                                                        cx.stop_propagation();
                                                        dialogs::open_rename_container_dialog(
                                                            rename_client.clone(),
                                                            rename_id.clone(),
                                                            rename_name.clone(),
                                                            window,
                                                            cx,
                                                        );
                                                    }),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted_fg)
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .child(SharedString::from(image)),
                            )
                            .child({
                                let cpu = stats
                                    .as_ref()
                                    .and_then(|s| s.cpu)
                                    .unwrap_or(0.0)
                                    .clamp(0.0, 100.0)
                                    as f32;
                                let cpu_label = stats
                                    .as_ref()
                                    .and_then(|s| s.cpu)
                                    .map(|v| format!("{v:.1}%"))
                                    .unwrap_or_else(|| "—".to_owned());
                                let mem = stats
                                    .as_ref()
                                    .and_then(|s| s.mem_perc)
                                    .unwrap_or(0.0)
                                    .clamp(0.0, 100.0)
                                    as f32;
                                let mem_label = match stats.as_ref() {
                                    Some(s) => match (s.mem_usage, s.mem_limit) {
                                        (Some(u), Some(l)) => {
                                            format!("{} / {}", format_bytes(u), format_bytes(l))
                                        }
                                        (Some(u), None) => format_bytes(u),
                                        _ => "—".to_owned(),
                                    },
                                    None => "—".to_owned(),
                                };
                                let net_in = rates
                                    .map(|r| format!("↓ {}/s", format_bytes(r.0)))
                                    .unwrap_or_else(|| "↓ —/s".to_owned());
                                let net_out = rates
                                    .map(|r| format!("↑ {}/s", format_bytes(r.1)))
                                    .unwrap_or_else(|| "↑ —/s".to_owned());
                                v_flex()
                                    .gap(px(6.0))
                                    .child(
                                        v_flex()
                                            .gap(px(3.0))
                                            .child(
                                                h_flex()
                                                    .justify_between()
                                                    .text_xs()
                                                    .text_color(muted_fg)
                                                    .child(gettext("CPU"))
                                                    .child(cpu_label),
                                            )
                                            .child(Progress::new(("container-cpu", ix)).value(cpu)),
                                    )
                                    .child(
                                        v_flex()
                                            .gap(px(3.0))
                                            .child(
                                                h_flex()
                                                    .justify_between()
                                                    .text_xs()
                                                    .text_color(muted_fg)
                                                    .child(gettext("Memory"))
                                                    .child(mem_label),
                                            )
                                            .child(
                                                Progress::new(("container-memory", ix)).value(mem),
                                            ),
                                    )
                                    .child(
                                        h_flex()
                                            .justify_between()
                                            .text_xs()
                                            .text_color(muted_fg)
                                            .child(net_in)
                                            .child(net_out),
                                    )
                            })
                            .child(
                                h_flex()
                                    .justify_between()
                                    .items_center()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(muted_fg)
                                            .child(SharedString::from(short_id(&id).to_owned())),
                                    )
                                    .when_some(pod, |row, pod_name| {
                                        row.child(Tag::secondary().small().child(pod_name))
                                    })
                                    .child(
                                        h_flex()
                                            .gap(px(4.0))
                                            .when(status.can_start(), |row| {
                                                let c = client.clone();
                                                let action_id = id.clone();
                                                row.child(
                                                    Button::new(("grid-container-start", ix))
                                                        .primary()
                                                        .xsmall()
                                                        .icon(IconName::Play)
                                                        .tooltip(gettext("Start container"))
                                                        .accessibility_label(gettext(
                                                            "Start container",
                                                        ))
                                                        .on_click(move |_, _, cx| {
                                                            cx.stop_propagation();
                                                            c.update(cx, |c, cx| {
                                                                c.start_container(
                                                                    action_id.clone(),
                                                                    cx,
                                                                )
                                                            })
                                                        }),
                                                )
                                            })
                                            .when(status.can_restart(), |row| {
                                                let c = client.clone();
                                                let action_id = id.clone();
                                                row.child(
                                                    Button::new(("grid-container-restart", ix))
                                                        .ghost()
                                                        .xsmall()
                                                        .icon(IconName::RefreshCw)
                                                        .tooltip(gettext("Restart container"))
                                                        .accessibility_label(gettext(
                                                            "Restart container",
                                                        ))
                                                        .on_click(move |_, _, cx| {
                                                            cx.stop_propagation();
                                                            c.update(cx, |c, cx| {
                                                                c.restart_container(
                                                                    action_id.clone(),
                                                                    cx,
                                                                )
                                                            })
                                                        }),
                                                )
                                            })
                                            .when(status.can_stop(), |row| {
                                                let c = client.clone();
                                                let action_id = id.clone();
                                                row.child(
                                                    Button::new(("grid-container-stop", ix))
                                                        .ghost()
                                                        .xsmall()
                                                        .icon(IconName::Square)
                                                        .tooltip(gettext("Stop container"))
                                                        .accessibility_label(gettext(
                                                            "Stop container",
                                                        ))
                                                        .on_click(move |_, _, cx| {
                                                            cx.stop_propagation();
                                                            c.update(cx, |c, cx| {
                                                                c.stop_container(
                                                                    action_id.clone(),
                                                                    cx,
                                                                )
                                                            })
                                                        }),
                                                )
                                            })
                                            .when(status.can_pause(), |row| {
                                                let c = client.clone();
                                                let action_id = id.clone();
                                                row.child(
                                                    Button::new(("grid-container-pause", ix))
                                                        .ghost()
                                                        .xsmall()
                                                        .icon(IconName::Pause)
                                                        .tooltip(gettext("Pause container"))
                                                        .accessibility_label(gettext(
                                                            "Pause container",
                                                        ))
                                                        .on_click(move |_, _, cx| {
                                                            cx.stop_propagation();
                                                            c.update(cx, |c, cx| {
                                                                c.pause_container(
                                                                    action_id.clone(),
                                                                    cx,
                                                                )
                                                            })
                                                        }),
                                                )
                                            })
                                            .when(status.can_resume(), |row| {
                                                let c = client.clone();
                                                let action_id = id.clone();
                                                row.child(
                                                    Button::new(("grid-container-resume", ix))
                                                        .ghost()
                                                        .xsmall()
                                                        .icon(IconName::Play)
                                                        .tooltip(gettext("Resume container"))
                                                        .accessibility_label(gettext(
                                                            "Resume container",
                                                        ))
                                                        .on_click(move |_, _, cx| {
                                                            cx.stop_propagation();
                                                            c.update(cx, |c, cx| {
                                                                c.unpause_container(
                                                                    action_id.clone(),
                                                                    cx,
                                                                )
                                                            })
                                                        }),
                                                )
                                            })
                                            .when(status.can_force_delete(), |row| {
                                                let c = client.clone();
                                                let action_id = id.clone();
                                                let delete_name = name.clone();
                                                row.child(
                                                    Button::new(("grid-container-delete", ix))
                                                        .ghost()
                                                        .xsmall()
                                                        .icon(IconName::Delete)
                                                        .tooltip(gettext("Delete container"))
                                                        .accessibility_label(gettext(
                                                            "Delete container",
                                                        ))
                                                        .on_click(move |_, window, cx| {
                                                            cx.stop_propagation();
                                                            let c2 = c.clone();
                                                            let id = action_id.clone();
                                                            dialogs::open_confirm_dialog(
                                                                gettext("Delete Container"),
                                                                format!(
                                                                    "{} {delete_name}?",
                                                                    gettext("Delete")
                                                                ),
                                                                gettext("Delete"),
                                                                move |cx| {
                                                                    c2.update(cx, |c, cx| {
                                                                        c.delete_container(
                                                                            id.clone(),
                                                                            true,
                                                                            cx,
                                                                        )
                                                                    })
                                                                },
                                                                window,
                                                                cx,
                                                            );
                                                        }),
                                                )
                                            }),
                                    ),
                            )
                    };
                    let first = tile(row_ix * 2);
                    h_flex()
                        .w_full()
                        .gap(px(8.0))
                        .child(first)
                        .when(row_ix * 2 + 1 < items.len(), |row| {
                            row.child(tile(row_ix * 2 + 1))
                        })
                })
                .collect()
        },
    )
    .flex_1()
    .max_w(px(620.0))
    .self_center()
}

pub fn render_containers_panel<V: Render>(
    view: Entity<V>,
    client: Entity<ClientEntity>,
    metrics: &HashMap<String, dto::ContainerStats>,
    network_rates: &HashMap<String, (u64, u64)>,
    search_input: &Entity<InputState>,
    only_running: bool,
    sort_by_image: bool,
    sort_descending: bool,
    grid_view: bool,
    running_first: bool,
    on_toggle_running: impl Fn(&mut App) + 'static,
    on_toggle_sort_attribute: impl Fn(&mut App) + 'static,
    on_toggle_sort_direction: impl Fn(&mut App) + 'static,
    on_toggle_view: impl Fn(&mut App) + 'static,
    on_toggle_running_first: impl Fn(&mut App) + 'static,
    on_select: impl Fn(SelectedItem, &mut App) + Clone + 'static,
    cx: &App,
) -> impl IntoElement {
    let query = search_input.read(cx).value().to_lowercase();
    let client_ref = client.read(cx);
    let pod_names: HashMap<String, String> = client_ref
        .pods()
        .iter()
        .map(|pod| (pod.id.clone(), pod.name.clone()))
        .collect();
    let mut items: Vec<ContainerRowItem> = client_ref
        .containers()
        .iter()
        .map(container_summary)
        .filter(|container| !container.is_infra)
        .filter(|c| {
            let status = ContainerStatus::from(c.status);
            if only_running && status != ContainerStatus::Running {
                return false;
            }
            if query.is_empty() {
                return true;
            }
            c.name.to_lowercase().contains(&query)
                || c.image_name
                    .as_deref()
                    .unwrap_or_default()
                    .to_lowercase()
                    .contains(&query)
                || c.id.to_lowercase().contains(&query)
        })
        .map(|c| ContainerRowItem {
            id: c.id.clone(),
            name: c.name.clone(),
            image: c
                .image_name
                .clone()
                .unwrap_or_else(|| short_id(&c.image_id).to_owned()),
            status: ContainerStatus::from(c.status),
            pod: c.pod_id.as_ref().and_then(|id| pod_names.get(id).cloned()),
        })
        .collect();

    items.sort_by(|left, right| {
        if running_first && left.status != right.status {
            if left.status == ContainerStatus::Running {
                return std::cmp::Ordering::Less;
            }
            if right.status == ContainerStatus::Running {
                return std::cmp::Ordering::Greater;
            }
        }
        let order = if sort_by_image {
            left.image.to_lowercase().cmp(&right.image.to_lowercase())
        } else {
            left.name.to_lowercase().cmp(&right.name.to_lowercase())
        };
        if sort_descending {
            order.reverse()
        } else {
            order
        }
    });

    let count = items.len();
    let theme = cx.theme();
    let border_color = theme.border;
    let muted_fg = theme.muted_foreground;
    let secondary_bg = theme.secondary;

    v_flex()
        .flex_1()
        .size_full()
        .gap(px(16.0))
        .p(px(20.0))
        .child(
            v_flex()
                .gap(px(10.0))
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .gap(px(12.0))
                        .child(
                            v_flex()
                                .gap(px(3.0))
                                .child(
                                    div()
                                        .text_xl()
                                        .font_semibold()
                                        .child(SharedString::from(gettext("Containers"))),
                                )
                                .child(div().text_xs().text_color(muted_fg).child(
                                    SharedString::from(format!(
                                        "{count} {}",
                                        gettext("containers")
                                    )),
                                )),
                        )
                        .child(
                            h_flex()
                                .gap(px(8.0))
                                .items_center()
                                .child(div().text_xs().text_color(muted_fg).child(
                                    SharedString::from(format!("{count} {}", gettext("shown"))),
                                ))
                                .child({
                                    let c = client.clone();
                                    Button::new("toolbar-prune-containers")
                                        .outline()
                                        .small()
                                        .icon(IconName::Delete)
                                        .tooltip(gettext("Prune stopped containers"))
                                        .accessibility_label(gettext("Prune containers"))
                                        .on_click(move |_, window, cx| {
                                            let c2 = c.clone();
                                            dialogs::open_prune_confirm_dialog(
                                                gettext("Prune Containers"),
                                                gettext("Remove all stopped containers?"),
                                                move |cx| {
                                                    c2.update(cx, |cl, cx| {
                                                        cl.prune_containers(
                                                            opts::ContainersPruneOpts::default(),
                                                            cx,
                                                        )
                                                    });
                                                },
                                                window,
                                                cx,
                                            );
                                        })
                                })
                                .child({
                                    let c = client.clone();
                                    Button::new("toolbar-create-container")
                                        .primary()
                                        .small()
                                        .icon(IconName::Plus)
                                        .tooltip(gettext("Create container"))
                                        .accessibility_label(gettext("Create container"))
                                        .on_click(move |_, window, cx| {
                                            dialogs::open_create_container_dialog(
                                                c.clone(),
                                                window,
                                                cx,
                                            )
                                        })
                                }),
                        ),
                )
                .child(
                    h_flex()
                        .w_full()
                        .gap(px(8.0))
                        .items_center()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(Input::new(search_input).small()),
                        )
                        .child(
                            Button::new("sort-container-attribute")
                                .outline()
                                .small()
                                .icon(IconName::SortAscending)
                                .tooltip(if sort_by_image {
                                    gettext("Sort: Image")
                                } else {
                                    gettext("Sort: Name")
                                })
                                .accessibility_label(gettext("Toggle container sort field"))
                                .on_click(move |_, _, cx| on_toggle_sort_attribute(cx)),
                        )
                        .child(
                            Button::new("sort-container-direction")
                                .ghost()
                                .small()
                                .icon(if sort_descending {
                                    IconName::ArrowDown
                                } else {
                                    IconName::ArrowUp
                                })
                                .accessibility_label(gettext("Toggle sort direction"))
                                .tooltip(gettext("Toggle sort direction"))
                                .on_click(move |_, _, cx| on_toggle_sort_direction(cx)),
                        )
                        .child(
                            Button::new("toggle-container-view")
                                .ghost()
                                .small()
                                .icon(if grid_view {
                                    IconName::LayoutDashboard
                                } else {
                                    IconName::HardDrive
                                })
                                .tooltip(if grid_view {
                                    gettext("Grid")
                                } else {
                                    gettext("List")
                                })
                                .accessibility_label(gettext("Toggle container view"))
                                .on_click(move |_, _, cx| on_toggle_view(cx)),
                        )
                        .child(
                            Button::new("toggle-running-first")
                                .when(running_first, |b| b.primary())
                                .when(!running_first, |b| b.ghost())
                                .small()
                                .icon(IconName::Cpu)
                                .tooltip(gettext("Show running containers first"))
                                .accessibility_label(gettext("Toggle running containers first"))
                                .on_click(move |_, _, cx| on_toggle_running_first(cx)),
                        )
                        .child(
                            Button::new("filter-running-containers")
                                .small()
                                .when(only_running, |b| b.primary())
                                .when(!only_running, |b| b.outline())
                                .icon(IconName::CircleCheck)
                                .tooltip(gettext("Show running containers only"))
                                .accessibility_label(gettext("Toggle running only filter"))
                                .on_click(move |_, _, cx| on_toggle_running(cx)),
                        ),
                ),
        )
        .child(if count == 0 {
            div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_sm()
                .text_color(muted_fg)
                .child(SharedString::from(gettext("No containers found")))
                .into_any_element()
        } else {
            if grid_view {
                render_container_grid(
                    view.clone(),
                    client.clone(),
                    metrics.clone(),
                    network_rates.clone(),
                    items,
                    on_select.clone(),
                    border_color,
                    muted_fg,
                    secondary_bg,
                )
                .into_any_element()
            } else {
                let item_sizes = vec![gpui::size(px(0.0), px(70.0)); count];
                let client_for_list = client.clone();

                v_virtual_list(
                    view,
                    "containers-vlist",
                    item_sizes.into(),
                    move |_this, visible_range, _window, _cx| {
                        visible_range
                            .map(|ix| {
                                let c = &items[ix];
                                let status = c.status;
                                let cid = c.id.clone();
                                let name = c.name.clone();
                                let image = c.image.clone();
                                let select_row = on_select.clone();
                                let select_id = cid.clone();

                                h_flex()
                                    .w_full()
                                    .h(px(62.0))
                                    .px(px(14.0))
                                    .mb(px(8.0))
                                    .rounded(px(8.0))
                                    .border_1()
                                    .border_color(border_color)
                                    .bg(secondary_bg)
                                    .id(("container-list-row", ix))
                                    .on_click(move |_, _, cx| {
                                        select_row(SelectedItem::Container(select_id.clone()), cx);
                                    })
                                    .items_center()
                                    .justify_between()
                                    .gap(px(12.0))
                                    .child(
                                        v_flex()
                                            .flex_1()
                                            .min_w_0()
                                            .gap(px(2.0))
                                            .child(
                                                h_flex()
                                                    .gap(px(8.0))
                                                    .items_center()
                                                    .child(
                                                        div().font_semibold().text_sm().child(
                                                            SharedString::from(name.clone()),
                                                        ),
                                                    )
                                                    .child(container_status_tag(status)),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(muted_fg)
                                                    .overflow_hidden()
                                                    .whitespace_nowrap()
                                                    .text_ellipsis()
                                                    .child(SharedString::from(format!(
                                                        "{} • {}",
                                                        image,
                                                        short_id(&cid)
                                                    ))),
                                            ),
                                    )
                                    .child(
                                        h_flex()
                                            .gap(px(6.0))
                                            .when(status.can_start(), |row| {
                                                let client = client_for_list.clone();
                                                let id = cid.clone();
                                                row.child(
                                                    Button::new(("start-c", ix))
                                                        .primary()
                                                        .xsmall()
                                                        .icon(IconName::Play)
                                                        .tooltip(gettext("Start container"))
                                                        .accessibility_label(gettext(
                                                            "Start container",
                                                        ))
                                                        .on_click(move |_, _, cx| {
                                                            cx.stop_propagation();
                                                            client.update(cx, |c, cx| {
                                                                c.start_container(id.clone(), cx);
                                                            });
                                                        }),
                                                )
                                            })
                                            .when(status.can_stop(), |row| {
                                                let client = client_for_list.clone();
                                                let id = cid.clone();
                                                row.child(
                                                    Button::new(("stop-c", ix))
                                                        .outline()
                                                        .xsmall()
                                                        .icon(IconName::Square)
                                                        .tooltip(gettext("Stop container"))
                                                        .accessibility_label(gettext(
                                                            "Stop container",
                                                        ))
                                                        .on_click(move |_, _, cx| {
                                                            cx.stop_propagation();
                                                            client.update(cx, |c, cx| {
                                                                c.stop_container(id.clone(), cx);
                                                            });
                                                        }),
                                                )
                                            })
                                            .when(status.can_restart(), |row| {
                                                let client = client_for_list.clone();
                                                let id = cid.clone();
                                                row.child(
                                                    Button::new(("restart-c", ix))
                                                        .ghost()
                                                        .xsmall()
                                                        .icon(IconName::RefreshCw)
                                                        .tooltip(gettext("Restart container"))
                                                        .accessibility_label(gettext(
                                                            "Restart container",
                                                        ))
                                                        .on_click(move |_, _, cx| {
                                                            cx.stop_propagation();
                                                            client.update(cx, |c, cx| {
                                                                c.restart_container(id.clone(), cx);
                                                            });
                                                        }),
                                                )
                                            })
                                            .when(status.can_pause(), |row| {
                                                let client = client_for_list.clone();
                                                let id = cid.clone();
                                                row.child(
                                                    Button::new(("pause-c", ix))
                                                        .ghost()
                                                        .xsmall()
                                                        .icon(IconName::Pause)
                                                        .tooltip(gettext("Pause container"))
                                                        .accessibility_label(gettext(
                                                            "Pause container",
                                                        ))
                                                        .on_click(move |_, _, cx| {
                                                            cx.stop_propagation();
                                                            client.update(cx, |c, cx| {
                                                                c.pause_container(id.clone(), cx);
                                                            });
                                                        }),
                                                )
                                            })
                                            .when(status.can_resume(), |row| {
                                                let client = client_for_list.clone();
                                                let id = cid.clone();
                                                row.child(
                                                    Button::new(("resume-c", ix))
                                                        .primary()
                                                        .xsmall()
                                                        .icon(IconName::Play)
                                                        .tooltip(gettext("Resume container"))
                                                        .accessibility_label(gettext(
                                                            "Resume container",
                                                        ))
                                                        .on_click(move |_, _, cx| {
                                                            cx.stop_propagation();
                                                            client.update(cx, |c, cx| {
                                                                c.unpause_container(id.clone(), cx);
                                                            });
                                                        }),
                                                )
                                            })
                                            .when(status.can_force_delete(), |row| {
                                                let client = client_for_list.clone();
                                                let id = cid.clone();
                                                row.child(
                                                    Button::new(("del-c", ix))
                                                        .danger()
                                                        .xsmall()
                                                        .icon(IconName::Delete)
                                                        .tooltip(gettext("Delete container"))
                                                        .accessibility_label(gettext(
                                                            "Delete container",
                                                        ))
                                                        .on_click(move |_, _, cx| {
                                                            cx.stop_propagation();
                                                            client.update(cx, |c, cx| {
                                                                c.delete_container(
                                                                    id.clone(),
                                                                    true,
                                                                    cx,
                                                                );
                                                            });
                                                        }),
                                                )
                                            }),
                                    )
                            })
                            .collect()
                    },
                )
                .flex_1()
                .into_any_element()
            }
        })
}

pub fn render_pods_panel<V: Render>(
    view: Entity<V>,
    client: Entity<ClientEntity>,
    sort_descending: bool,
    on_toggle_sort_direction: impl Fn(&mut App) + 'static,
    on_select: impl Fn(SelectedItem, &mut App) + Clone + 'static,
    cx: &App,
) -> impl IntoElement {
    let mut items: Vec<dto::PodSummary> = client.read(cx).pods().to_vec();
    items.sort_by(|a, b| {
        let order = a.name.to_lowercase().cmp(&b.name.to_lowercase());
        if sort_descending {
            order.reverse()
        } else {
            order
        }
    });
    let count = items.len();
    let theme = cx.theme();
    let border_color = theme.border;
    let muted_fg = theme.muted_foreground;
    let secondary_bg = theme.secondary;

    v_flex()
        .flex_1()
        .size_full()
        .p(px(16.0))
        .gap(px(12.0))
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .child(
                    div()
                        .text_lg()
                        .font_semibold()
                        .child(SharedString::from(gettext("Pods"))),
                )
                .child(
                    h_flex()
                        .gap(px(8.0))
                        .child(
                            Button::new("sort-pods-direction")
                                .ghost()
                                .small()
                                .icon(if sort_descending {
                                    IconName::ArrowDown
                                } else {
                                    IconName::ArrowUp
                                })
                                .accessibility_label(gettext("Toggle sort direction"))
                                .on_click(move |_, _, cx| on_toggle_sort_direction(cx)),
                        )
                        .child({
                            let c = client.clone();
                            Button::new("toolbar-create-pod")
                                .primary()
                                .small()
                                .icon(IconName::Plus)
                                .tooltip(gettext("Create pod"))
                                .accessibility_label(gettext("Create pod"))
                                .on_click(move |_, window, cx| {
                                    dialogs::open_create_pod_dialog(c.clone(), window, cx);
                                })
                        })
                        .child({
                            let c = client.clone();
                            Button::new("toolbar-prune-pods")
                                .outline()
                                .small()
                                .icon(IconName::Delete)
                                .tooltip(gettext("Prune stopped pods"))
                                .accessibility_label(gettext("Prune pods"))
                                .on_click(move |_, window, cx| {
                                    let c2 = c.clone();
                                    dialogs::open_prune_confirm_dialog(
                                        gettext("Prune Pods"),
                                        gettext("Remove all non-running pods?"),
                                        move |cx| {
                                            c2.update(cx, |cl, cx| cl.prune_pods(cx));
                                        },
                                        window,
                                        cx,
                                    );
                                })
                        }),
                ),
        )
        .child(if count == 0 {
            div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_sm()
                .text_color(muted_fg)
                .child(SharedString::from(gettext("No pods found")))
                .into_any_element()
        } else {
            let item_sizes = vec![gpui::size(px(0.0), px(70.0)); count];
            let client_for_list = client.clone();

            v_virtual_list(
                view,
                "pods-vlist",
                item_sizes.into(),
                move |_this, visible_range, _window, _cx| {
                    visible_range
                        .map(|ix| {
                            let pod = &items[ix];
                            let status = PodStatus::from(pod.status);
                            let pid = pod.id.clone();
                            let select_id = pid.clone();
                            let select_row = on_select.clone();

                            h_flex()
                                .w_full()
                                .h(px(62.0))
                                .px(px(14.0))
                                .mb(px(8.0))
                                .rounded(px(8.0))
                                .border_1()
                                .border_color(border_color)
                                .bg(secondary_bg)
                                .id(("pod-row", ix))
                                .on_click(move |_, _, cx| {
                                    select_row(SelectedItem::Pod(select_id.clone()), cx);
                                })
                                .items_center()
                                .justify_between()
                                .gap(px(12.0))
                                .child(
                                    v_flex()
                                        .flex_1()
                                        .gap(px(2.0))
                                        .child(
                                            h_flex()
                                                .gap(px(8.0))
                                                .items_center()
                                                .child(
                                                    div().font_semibold().text_sm().child(
                                                        SharedString::from(pod.name.clone()),
                                                    ),
                                                )
                                                .child(pod_status_tag(status)),
                                        )
                                        .child(
                                            div().text_xs().text_color(muted_fg).child(
                                                SharedString::from(short_id(&pid).to_owned()),
                                            ),
                                        ),
                                )
                                .child(
                                    h_flex()
                                        .gap(px(6.0))
                                        .when(status.can_start(), |row| {
                                            let client = client_for_list.clone();
                                            let id = pid.clone();
                                            row.child(
                                                Button::new(("start-p", ix))
                                                    .primary()
                                                    .xsmall()
                                                    .icon(IconName::Play)
                                                    .tooltip(gettext("Start pod"))
                                                    .accessibility_label(gettext("Start pod"))
                                                    .on_click(move |_, _, cx| {
                                                        cx.stop_propagation();
                                                        client.update(cx, |c, cx| {
                                                            c.start_pod(id.clone(), cx);
                                                        });
                                                    }),
                                            )
                                        })
                                        .when(status.can_stop(), |row| {
                                            let client = client_for_list.clone();
                                            let id = pid.clone();
                                            row.child(
                                                Button::new(("stop-p", ix))
                                                    .outline()
                                                    .xsmall()
                                                    .icon(IconName::Square)
                                                    .tooltip(gettext("Stop pod"))
                                                    .accessibility_label(gettext("Stop pod"))
                                                    .on_click(move |_, _, cx| {
                                                        cx.stop_propagation();
                                                        client.update(cx, |c, cx| {
                                                            c.stop_pod(id.clone(), cx);
                                                        });
                                                    }),
                                            )
                                        })
                                        .when(status.can_restart(), |row| {
                                            let client = client_for_list.clone();
                                            let id = pid.clone();
                                            row.child(
                                                Button::new(("restart-p", ix))
                                                    .ghost()
                                                    .xsmall()
                                                    .icon(IconName::RefreshCw)
                                                    .tooltip(gettext("Restart pod"))
                                                    .accessibility_label(gettext("Restart pod"))
                                                    .on_click(move |_, _, cx| {
                                                        cx.stop_propagation();
                                                        client.update(cx, |c, cx| {
                                                            c.restart_pod(id.clone(), cx);
                                                        });
                                                    }),
                                            )
                                        })
                                        .when(status.can_pause(), |row| {
                                            let client = client_for_list.clone();
                                            let id = pid.clone();
                                            row.child(
                                                Button::new(("pause-p", ix))
                                                    .ghost()
                                                    .xsmall()
                                                    .icon(IconName::Pause)
                                                    .tooltip(gettext("Pause pod"))
                                                    .accessibility_label(gettext("Pause pod"))
                                                    .on_click(move |_, _, cx| {
                                                        cx.stop_propagation();
                                                        client.update(cx, |c, cx| {
                                                            c.pause_pod(id.clone(), cx);
                                                        });
                                                    }),
                                            )
                                        })
                                        .when(status.can_resume(), |row| {
                                            let client = client_for_list.clone();
                                            let id = pid.clone();
                                            row.child(
                                                Button::new(("resume-p", ix))
                                                    .primary()
                                                    .xsmall()
                                                    .icon(IconName::Play)
                                                    .tooltip(gettext("Resume pod"))
                                                    .accessibility_label(gettext("Resume pod"))
                                                    .on_click(move |_, _, cx| {
                                                        cx.stop_propagation();
                                                        client.update(cx, |c, cx| {
                                                            c.unpause_pod(id.clone(), cx);
                                                        });
                                                    }),
                                            )
                                        })
                                        .child({
                                            let client = client_for_list.clone();
                                            let id = pid.clone();
                                            Button::new(("del-p", ix))
                                                .danger()
                                                .xsmall()
                                                .icon(IconName::Delete)
                                                .tooltip(gettext("Delete pod"))
                                                .accessibility_label(gettext("Delete pod"))
                                                .on_click(move |_, _, cx| {
                                                    cx.stop_propagation();
                                                    client.update(cx, |c, cx| {
                                                        c.delete_pod(id.clone(), true, cx);
                                                    });
                                                })
                                        }),
                                )
                        })
                        .collect()
                },
            )
            .flex_1()
            .into_any_element()
        })
}

pub fn render_images_panel<V: Render>(
    view: Entity<V>,
    client: Entity<ClientEntity>,
    sort_by_tag: bool,
    sort_descending: bool,
    on_toggle_sort_attribute: impl Fn(&mut App) + 'static,
    on_toggle_sort_direction: impl Fn(&mut App) + 'static,
    on_search_images: impl Fn(&mut App) + 'static,
    on_select: impl Fn(SelectedItem, &mut App) + Clone + 'static,
    cx: &App,
) -> impl IntoElement {
    let mut items: Vec<dto::ImageSummary> = client
        .read(cx)
        .images()
        .iter()
        .map(|img| dto::ImageSummary {
            created: img.created,
            dangling: img.dangling,
            id: img.id.clone(),
            repo_tags: img.repo_tags.clone(),
            size: img.size,
        })
        .collect();
    items.sort_by(|a, b| {
        let key = |image: &dto::ImageSummary| {
            let mut tags = image.repo_tags.iter().cloned().collect::<Vec<_>>();
            tags.sort();
            let tag = tags
                .first()
                .cloned()
                .unwrap_or_else(|| short_id(&image.id).to_owned());
            if sort_by_tag {
                tag.rsplit_once(':')
                    .map(|(_, tag)| tag.to_owned())
                    .unwrap_or(tag)
            } else {
                tag.rsplit_once(':')
                    .map(|(name, _)| name.to_owned())
                    .unwrap_or(tag)
            }
        };
        let order = key(a).to_lowercase().cmp(&key(b).to_lowercase());
        if sort_descending {
            order.reverse()
        } else {
            order
        }
    });
    let count = items.len();
    let theme = cx.theme();
    let border_color = theme.border;
    let muted_fg = theme.muted_foreground;
    let secondary_bg = theme.secondary;

    v_flex()
        .flex_1()
        .size_full()
        .p(px(16.0))
        .gap(px(12.0))
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .child(
                    div()
                        .text_lg()
                        .font_semibold()
                        .child(SharedString::from(gettext("Images"))),
                )
                .child(
                    h_flex()
                        .gap(px(8.0))
                        .child(
                            Button::new("sort-images-attribute")
                                .outline()
                                .small()
                                .icon(IconName::SortAscending)
                                .tooltip(if sort_by_tag {
                                    gettext("Sort: Tag")
                                } else {
                                    gettext("Sort: Name")
                                })
                                .accessibility_label(gettext("Toggle image sort field"))
                                .on_click(move |_, _, cx| on_toggle_sort_attribute(cx)),
                        )
                        .child(
                            Button::new("sort-images-direction")
                                .ghost()
                                .small()
                                .icon(if sort_descending {
                                    IconName::ArrowDown
                                } else {
                                    IconName::ArrowUp
                                })
                                .accessibility_label(gettext("Toggle sort direction"))
                                .tooltip(gettext("Toggle sort direction"))
                                .on_click(move |_, _, cx| on_toggle_sort_direction(cx)),
                        )
                        .child({
                            let c = client.clone();
                            Button::new("toolbar-pull-image")
                                .primary()
                                .small()
                                .icon(IconName::ArrowDown)
                                .tooltip(gettext("Pull image by registry reference"))
                                .accessibility_label(gettext("Pull image"))
                                .on_click(move |_, window, cx| {
                                    dialogs::open_pull_image_dialog(c.clone(), window, cx);
                                })
                        })
                        .child(
                            Button::new("toolbar-search-images")
                                .ghost()
                                .small()
                                .icon(IconName::Search)
                                .tooltip(gettext("Search image registries"))
                                .accessibility_label(gettext("Search images"))
                                .on_click(move |_, _, cx| on_search_images(cx)),
                        )
                        .child({
                            let c = client.clone();
                            Button::new("toolbar-build-image")
                                .outline()
                                .small()
                                .icon(IconName::Plus)
                                .tooltip(gettext("Build image"))
                                .accessibility_label(gettext("Build image"))
                                .on_click(move |_, window, cx| {
                                    dialogs::open_build_image_dialog(c.clone(), window, cx);
                                })
                        })
                        .child({
                            let c = client.clone();
                            Button::new("toolbar-prune-images")
                                .outline()
                                .small()
                                .icon(IconName::Delete)
                                .tooltip(gettext("Prune unused images"))
                                .accessibility_label(gettext("Prune images"))
                                .on_click(move |_, window, cx| {
                                    let c2 = c.clone();
                                    dialogs::open_prune_confirm_dialog(
                                        gettext("Prune Images"),
                                        gettext("Remove all unused images?"),
                                        move |cx| {
                                            c2.update(cx, |cl, cx| {
                                                cl.prune_images(
                                                    opts::ImagesPruneOpts {
                                                        all: true,
                                                        ..Default::default()
                                                    },
                                                    cx,
                                                );
                                            });
                                        },
                                        window,
                                        cx,
                                    );
                                })
                        }),
                ),
        )
        .child(if count == 0 {
            div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_sm()
                .text_color(muted_fg)
                .child(SharedString::from(gettext("No images found")))
                .into_any_element()
        } else {
            let item_sizes = vec![gpui::size(px(0.0), px(70.0)); count];
            let client_for_list = client.clone();

            v_virtual_list(
                view,
                "images-vlist",
                item_sizes.into(),
                move |_this, visible_range, _window, _cx| {
                    visible_range
                        .map(|ix| {
                            let img = &items[ix];
                            let iid = img.id.clone();
                            let select_id = iid.clone();
                            let select_row = on_select.clone();
                            let title = if img.repo_tags.is_empty() {
                                short_id(&iid).to_owned()
                            } else {
                                img.repo_tags.iter().cloned().collect::<Vec<_>>().join(", ")
                            };

                            h_flex()
                                .w_full()
                                .h(px(62.0))
                                .px(px(14.0))
                                .mb(px(8.0))
                                .rounded(px(8.0))
                                .border_1()
                                .border_color(border_color)
                                .bg(secondary_bg)
                                .id(("image-row", ix))
                                .on_click(move |_, _, cx| {
                                    select_row(SelectedItem::Image(select_id.clone()), cx);
                                })
                                .items_center()
                                .justify_between()
                                .gap(px(12.0))
                                .child(
                                    v_flex()
                                        .flex_1()
                                        .min_w_0()
                                        .gap(px(2.0))
                                        .child(
                                            div()
                                                .font_semibold()
                                                .text_sm()
                                                .child(SharedString::from(title)),
                                        )
                                        .child(div().text_xs().text_color(muted_fg).child(
                                            SharedString::from(format!(
                                                "{} • {}",
                                                format_bytes(img.size),
                                                short_id(&iid)
                                            )),
                                        )),
                                )
                                .child(h_flex().gap(px(6.0)).child({
                                    let client = client_for_list.clone();
                                    let id = iid.clone();
                                    Button::new(("del-i", ix))
                                        .danger()
                                        .xsmall()
                                        .icon(IconName::Delete)
                                        .tooltip(gettext("Delete image"))
                                        .accessibility_label(gettext("Delete image"))
                                        .on_click(move |_, _, cx| {
                                            cx.stop_propagation();
                                            client.update(cx, |c, cx| {
                                                c.delete_image(id.clone(), false, cx);
                                            });
                                        })
                                }))
                        })
                        .collect()
                },
            )
            .flex_1()
            .into_any_element()
        })
}

pub fn render_volumes_panel<V: Render>(
    view: Entity<V>,
    client: Entity<ClientEntity>,
    sort_by_age: bool,
    sort_descending: bool,
    on_toggle_sort_attribute: impl Fn(&mut App) + 'static,
    on_toggle_sort_direction: impl Fn(&mut App) + 'static,
    on_select: impl Fn(SelectedItem, &mut App) + Clone + 'static,
    cx: &App,
) -> impl IntoElement {
    let mut items: Vec<(String, String, String, i64)> = client
        .read(cx)
        .volumes()
        .iter()
        .map(|v| {
            (
                v.name.clone(),
                v.driver.clone(),
                v.mountpoint.clone(),
                v.created_at,
            )
        })
        .collect();
    items.sort_by(|a, b| {
        let order = if sort_by_age {
            a.3.cmp(&b.3)
        } else {
            a.0.to_lowercase().cmp(&b.0.to_lowercase())
        };
        if sort_descending {
            order.reverse()
        } else {
            order
        }
    });
    let count = items.len();
    let theme = cx.theme();
    let border_color = theme.border;
    let muted_fg = theme.muted_foreground;
    let secondary_bg = theme.secondary;

    v_flex()
        .flex_1()
        .size_full()
        .p(px(16.0))
        .gap(px(12.0))
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .child(
                    div()
                        .text_lg()
                        .font_semibold()
                        .child(SharedString::from(gettext("Volumes"))),
                )
                .child(
                    h_flex()
                        .gap(px(8.0))
                        .child(
                            Button::new("sort-volumes-attribute")
                                .outline()
                                .small()
                                .icon(IconName::SortAscending)
                                .tooltip(if sort_by_age {
                                    gettext("Sort: Age")
                                } else {
                                    gettext("Sort: Name")
                                })
                                .accessibility_label(gettext("Toggle volume sort field"))
                                .on_click(move |_, _, cx| on_toggle_sort_attribute(cx)),
                        )
                        .child(
                            Button::new("sort-volumes-direction")
                                .ghost()
                                .small()
                                .icon(if sort_descending {
                                    IconName::ArrowDown
                                } else {
                                    IconName::ArrowUp
                                })
                                .accessibility_label(gettext("Toggle sort direction"))
                                .tooltip(gettext("Toggle sort direction"))
                                .on_click(move |_, _, cx| on_toggle_sort_direction(cx)),
                        )
                        .child({
                            let c = client.clone();
                            Button::new("toolbar-create-volume")
                                .primary()
                                .small()
                                .icon(IconName::Plus)
                                .tooltip(gettext("Create volume"))
                                .accessibility_label(gettext("Create volume"))
                                .on_click(move |_, window, cx| {
                                    dialogs::open_create_volume_dialog(c.clone(), window, cx);
                                })
                        })
                        .child({
                            let c = client.clone();
                            Button::new("toolbar-prune-volumes")
                                .outline()
                                .small()
                                .icon(IconName::Delete)
                                .tooltip(gettext("Prune unused volumes"))
                                .accessibility_label(gettext("Prune volumes"))
                                .on_click(move |_, window, cx| {
                                    let c2 = c.clone();
                                    dialogs::open_prune_confirm_dialog(
                                        gettext("Prune Volumes"),
                                        gettext("Remove all unused volumes?"),
                                        move |cx| {
                                            c2.update(cx, |cl, cx| {
                                                cl.prune_volumes(
                                                    opts::VolumesPruneOpts::default(),
                                                    cx,
                                                );
                                            });
                                        },
                                        window,
                                        cx,
                                    );
                                })
                        }),
                ),
        )
        .child(if count == 0 {
            div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_sm()
                .text_color(muted_fg)
                .child(SharedString::from(gettext("No volumes found")))
                .into_any_element()
        } else {
            let item_sizes = vec![gpui::size(px(0.0), px(70.0)); count];
            let client_for_list = client.clone();

            v_virtual_list(
                view,
                "volumes-vlist",
                item_sizes.into(),
                move |_this, visible_range, _window, _cx| {
                    visible_range
                        .map(|ix| {
                            let (name, driver, mountpoint, _created_at) = &items[ix];
                            let vname = name.clone();
                            let select_id = vname.clone();
                            let select_row = on_select.clone();

                            h_flex()
                                .w_full()
                                .h(px(62.0))
                                .px(px(14.0))
                                .mb(px(8.0))
                                .rounded(px(8.0))
                                .border_1()
                                .border_color(border_color)
                                .bg(secondary_bg)
                                .id(("volume-row", ix))
                                .on_click(move |_, _, cx| {
                                    select_row(SelectedItem::Volume(select_id.clone()), cx);
                                })
                                .items_center()
                                .justify_between()
                                .gap(px(12.0))
                                .child(
                                    v_flex()
                                        .flex_1()
                                        .min_w_0()
                                        .gap(px(2.0))
                                        .child(
                                            div()
                                                .font_semibold()
                                                .text_sm()
                                                .child(SharedString::from(name.clone())),
                                        )
                                        .child(div().text_xs().text_color(muted_fg).child(
                                            SharedString::from(format!("{driver} • {mountpoint}")),
                                        )),
                                )
                                .child(h_flex().gap(px(6.0)).child({
                                    let client = client_for_list.clone();
                                    let name = vname.clone();
                                    Button::new(("del-v", ix))
                                        .danger()
                                        .xsmall()
                                        .icon(IconName::Delete)
                                        .tooltip(gettext("Delete volume"))
                                        .accessibility_label(gettext("Delete volume"))
                                        .on_click(move |_, _, cx| {
                                            cx.stop_propagation();
                                            client.update(cx, |c, cx| {
                                                c.delete_volume(name.clone(), false, cx);
                                            });
                                        })
                                }))
                        })
                        .collect()
                },
            )
            .flex_1()
            .into_any_element()
        })
}

pub fn render_info_panel(client: Entity<ClientEntity>, cx: &App) -> impl IntoElement {
    let client_ref = client.read(cx);
    let mut list = DescriptionList::new().columns(1).bordered(true);

    list = list
        .item(
            gettext("Connection"),
            client_ref.connection().name.clone(),
            1,
        )
        .item(gettext("Engine"), client_ref.engine_type().to_string(), 1)
        .item(gettext("URL"), client_ref.connection().url.clone(), 1);

    if let Some(info) = client_ref.info() {
        if let Some(v) = &info.version {
            list = list.item(gettext("Version"), v.clone(), 1);
        }
        if let Some(h) = &info.hostname {
            list = list.item(gettext("Hostname"), h.clone(), 1);
        }
        if let Some(os) = &info.os {
            list = list.item(gettext("OS"), os.clone(), 1);
        }
        if let Some(arch) = &info.arch {
            list = list.item(gettext("Architecture"), arch.clone(), 1);
        }
        if let Some(cpus) = info.cpus {
            list = list.item(gettext("CPUs"), cpus.to_string(), 1);
        }
        if let Some(mem) = info.mem_total {
            list = list.item(gettext("Memory"), format_bytes(mem), 1);
        }
        if let Some(sd) = &info.storage_driver {
            list = list.item(gettext("Storage Driver"), sd.clone(), 1);
        }
    }

    v_flex()
        .flex_1()
        .p(px(16.0))
        .gap(px(12.0))
        .child(
            div()
                .text_lg()
                .font_semibold()
                .child(SharedString::from(gettext("Engine Information"))),
        )
        .child(list)
}

pub fn render_actions_panel(client: Entity<ClientEntity>, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    let border_color = theme.border;
    let muted_fg = theme.muted_foreground;
    let secondary_bg = theme.secondary;
    let actions = client.read(cx).actions().to_vec();

    v_flex()
        .flex_1()
        .size_full()
        .p(px(16.0))
        .gap(px(12.0))
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .child(
                    div()
                        .text_lg()
                        .font_semibold()
                        .child(SharedString::from(gettext("Background Actions"))),
                )
                .child({
                    let c = client.clone();
                    Button::new("clear-finished-actions")
                        .outline()
                        .small()
                        .icon(IconName::Delete)
                        .label(gettext("Clear Finished"))
                        .on_click(move |_, _, cx| {
                            c.update(cx, |cl, cx| cl.clear_finished_actions(cx));
                        })
                }),
        )
        .child(if actions.is_empty() {
            div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_sm()
                .text_color(muted_fg)
                .child(SharedString::from(gettext("No recent actions")))
                .into_any_element()
        } else {
            v_flex()
                .gap(px(8.0))
                .children(actions.into_iter().map(|act| {
                    let state_tag = match act.state {
                        ActionState::Ongoing => Tag::info().small().child(gettext("Ongoing")),
                        ActionState::Finished => Tag::success().small().child(gettext("Finished")),
                        ActionState::Failed => Tag::danger().small().child(gettext("Failed")),
                        ActionState::Cancelled => {
                            Tag::warning().small().child(gettext("Cancelled"))
                        }
                    };
                    let output = act.output.clone();
                    let clipboard_output = output.join("\n");

                    v_flex()
                        .p(px(12.0))
                        .rounded(px(8.0))
                        .border_1()
                        .border_color(border_color)
                        .bg(secondary_bg)
                        .gap(px(4.0))
                        .child(
                            h_flex()
                                .justify_between()
                                .items_center()
                                .child(
                                    h_flex()
                                        .gap(px(8.0))
                                        .items_center()
                                        .when(act.state == ActionState::Ongoing, |row| {
                                            row.child(Spinner::new())
                                        })
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_semibold()
                                                .child(SharedString::from(act.description)),
                                        ),
                                )
                                .child(
                                    h_flex()
                                        .items_center()
                                        .gap(px(6.0))
                                        .when(!clipboard_output.is_empty(), |row| {
                                            let clipboard_output = clipboard_output.clone();
                                            row.child(
                                                Button::new(("copy-action-output", act.id))
                                                    .ghost()
                                                    .xsmall()
                                                    .label(gettext("Copy Output"))
                                                    .on_click(move |_, _, cx| {
                                                        cx.write_to_clipboard(
                                                            ClipboardItem::new_string(
                                                                clipboard_output.clone(),
                                                            ),
                                                        );
                                                    }),
                                            )
                                        })
                                        .child(state_tag),
                                ),
                        )
                        .when(!output.is_empty(), |box_el| {
                            box_el.child(
                                div()
                                    .id(("action-output-scroll", act.id))
                                    .max_h(px(240.0))
                                    .overflow_y_scroll()
                                    .rounded(px(5.0))
                                    .bg(cx.theme().background)
                                    .p(px(8.0))
                                    .child(v_flex().gap(px(2.0)).children(output.into_iter().map(
                                        |line| {
                                            div()
                                                .text_xs()
                                                .font_family("monospace")
                                                .text_color(muted_fg)
                                                .child(SharedString::from(line))
                                        },
                                    ))),
                            )
                        })
                }))
                .into_any_element()
        })
}
