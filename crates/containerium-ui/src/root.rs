use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use containerium_core::i18n::gettext;
use containerium_core::settings::{AppSettings, AppWindowFrameMode};
use containerium_engine::dto;
use gpui::AnyElement;
use gpui::App;
use gpui::Context;
use gpui::Entity;
use gpui::IntoElement;
use gpui::ParentElement;
use gpui::Render;
use gpui::SharedString;
use gpui::Styled;
use gpui::Subscription;
use gpui::Window;
use gpui::WindowDecorations;
use gpui::div;
use gpui::prelude::*;
use gpui::px;
use gpui_component::ActiveTheme;
use gpui_component::IconName;
use gpui_component::Root;
use gpui_component::StyledExt;
use gpui_component::TitleBar;
use gpui_component::WindowExt;
use gpui_component::h_flex;
use gpui_component::input::InputEvent;
use gpui_component::input::InputState;
use gpui_component::notification::Notification;
use gpui_component::spinner::Spinner;
use gpui_component::v_flex;

use crate::state::ClientEntity;
use crate::state::ClientEvent;
use crate::state::ConnectionManagerEntity;
use crate::state::ConnectionManagerEvent;

use crate::ui::components::DetailTab;
use crate::ui::components::terminal_view::TerminalEntity;
use crate::ui::components::traffic_light_controls;
use crate::ui::pages;
use crate::ui::pages::PanelTab;
use crate::ui::pages::SelectedItem;
use crate::ui::pages::containers::logs::LogViewerEntity;
use crate::ui::pages::inspect::InspectTarget;
use crate::ui::pages::inspect::InspectViewerEntity;
use crate::ui::pages::welcome;

fn containerium_titlebar(
    sidebar_collapsed: bool,
    on_toggle_sidebar: Option<std::rc::Rc<dyn Fn(&mut Window, &mut App)>>,
) -> impl IntoElement {
    let bar = h_flex()
        .w_full()
        .items_center()
        .gap(px(10.0))
        .child(traffic_light_controls())
        .when_some(on_toggle_sidebar, |bar, on_toggle_sidebar| {
            bar.child(
                gpui_component::sidebar::SidebarToggleButton::new()
                    .collapsed(sidebar_collapsed)
                    .on_click(move |_, window, cx| on_toggle_sidebar(window, cx)),
            )
        })
        .child(
            div()
                .flex_1()
                .text_center()
                .text_sm()
                .font_semibold()
                .child("Containerium"),
        )
        .child(div().w(px(94.0)));

    TitleBar::new().window_controls(false).child(bar)
}

pub struct PodsApp {
    connection_manager: Entity<ConnectionManagerEntity>,
    settings: AppSettings,
    window_frame_draft: AppWindowFrameMode,
    window_start_maximized_draft: bool,
    window_rounded_corners_draft: bool,
    active_tab: PanelTab,
    sidebar_collapsed: bool,
    selected_item: SelectedItem,
    details_tab: DetailTab,
    only_running: bool,
    container_sort_by_image: bool,
    container_sort_descending: bool,
    container_grid_view: bool,
    container_running_first: bool,
    pods_sort_descending: bool,
    images_sort_by_tag: bool,
    images_sort_descending: bool,
    volumes_sort_by_age: bool,
    volumes_sort_descending: bool,
    search_input: Entity<InputState>,
    image_search_input: Entity<InputState>,
    image_registry_input: Entity<InputState>,
    container_stats: Option<dto::ContainerStats>,
    container_top: Option<dto::Top>,
    container_metrics: HashMap<String, dto::ContainerStats>,
    container_network_rates: HashMap<String, (u64, u64)>,
    log_viewer: Option<Entity<LogViewerEntity>>,
    terminal_view: Option<Entity<TerminalEntity>>,
    inspect_viewer: Option<Entity<InspectViewerEntity>>,
    _subscriptions: Vec<Subscription>,
    _client_sub: Option<Subscription>,
}

impl PodsApp {
    pub fn new(settings: AppSettings, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let connection_manager = cx.new(|cx| ConnectionManagerEntity::new(settings.clone(), cx));
        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder(gettext("Search containers...")));
        let image_search_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder(gettext("Search registry images..."))
        });
        let image_registry_input = cx.new(|cx| {
            let mut input = InputState::new(window, cx)
                .placeholder("docker.io, quay.io, registry.fedoraproject.org");
            input.set_value(settings.image_search_registries.join(", "), window, cx);
            input
        });

        let search_sub = cx.observe(&search_input, |_, _, cx| cx.notify());
        let image_search_sub = cx.observe(&image_search_input, |_, _, cx| cx.notify());
        let image_search_enter_sub = cx.subscribe(
            &image_search_input,
            |this, input, event: &InputEvent, cx| {
                if !matches!(event, InputEvent::PressEnter { .. }) {
                    return;
                }
                let query = input.read(cx).value().trim().to_owned();
                if query.is_empty() {
                    return;
                }
                let registries = this.settings.image_search_registries.clone();
                if let Some(client) = this.connection_manager.read(cx).client().cloned() {
                    client.update(cx, |client, cx| {
                        client.search_images(query, registries, cx);
                    });
                }
            },
        );
        let registry_sub = cx.observe(&image_registry_input, |_, _, cx| cx.notify());
        let appearance_sub = cx.observe_window_appearance(window, |this, window, cx| {
            if this.settings.theme_mode == containerium_core::settings::AppThemeMode::System {
                crate::theme::sync_system_appearance(Some(window), cx);
            }
        });

        let layout_sub = cx.observe_window_bounds(window, |this, window, cx| {
            let should_collapse = window.bounds().size.width < px(880.0);
            if this.sidebar_collapsed != should_collapse {
                this.sidebar_collapsed = should_collapse;
                cx.notify();
            }
        });

        let mgr_sub = cx.subscribe_in(
            &connection_manager,
            window,
            |this, mgr, event, window, cx| match event {
                ConnectionManagerEvent::Error(msg) => {
                    window.push_notification(Notification::error(msg.clone()), cx);
                }
                ConnectionManagerEvent::ClientChanged => {
                    this.selected_item = SelectedItem::None;
                    this.details_tab = DetailTab::Overview;
                    this.container_stats = None;
                    this.container_top = None;
                    this.container_metrics.clear();
                    this.container_network_rates.clear();
                    this.log_viewer = None;
                    this.terminal_view = None;
                    this.inspect_viewer = None;
                    if let Some(client) = mgr.read(cx).client().cloned() {
                        let csub =
                            cx.subscribe_in(&client, window, |_this, _client, ev, window, cx| {
                                match ev {
                                    ClientEvent::Error(msg) => {
                                        let notification =
                                            if msg.contains("has no defined healthcheck") {
                                                Notification::warning(gettext(
                                                    "This container has no health check configured",
                                                ))
                                            } else {
                                                Notification::error(msg.clone())
                                            };
                                        window.push_notification(notification, cx);
                                    }
                                    ClientEvent::ActionSuccess(msg) => {
                                        window.push_notification(
                                            Notification::success(msg.clone()),
                                            cx,
                                        );
                                    }
                                    ClientEvent::Refreshed => cx.notify(),
                                }
                            });
                        this._client_sub = Some(csub);
                    } else {
                        this._client_sub = None;
                    }
                    cx.notify();
                }
                ConnectionManagerEvent::ConnectionsChanged => cx.notify(),
            },
        );

        // Refresh the container list and resource cards in the background.
        cx.spawn(async move |this, cx| {
            loop {
                let refresh_interval = match this.update(cx, |this, _| {
                    Duration::from_secs(this.settings.resource_refresh_interval_secs.clamp(1, 60))
                }) {
                    Ok(interval) => interval,
                    Err(_) => break,
                };
                cx.background_executor().timer(refresh_interval).await;
                let engine = match this.update(cx, |this, cx| {
                    let client = this.connection_manager.read(cx).client().cloned();
                    if let Some(client) = client {
                        client.update(cx, |client, cx| client.refresh(cx));
                        if this.active_tab == PanelTab::Containers {
                            Some(client.read(cx).engine().clone())
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                }) {
                    Ok(engine) => engine,
                    Err(_) => break,
                };

                if let Some(engine) = engine {
                    if let Ok(stats) = ClientEntity::fetch_all_container_stats(engine).await {
                        let keep_running = this
                            .update(cx, |this, cx| {
                                if let SelectedItem::Container(id) = &this.selected_item {
                                    this.container_stats = stats
                                        .iter()
                                        .find(|(container_id, _)| container_id == id)
                                        .map(|(_, stats)| stats.clone());
                                }
                                this.container_network_rates = stats
                                    .iter()
                                    .filter_map(|(id, current)| {
                                        let previous = this.container_metrics.get(id)?;
                                        let input =
                                            current.net_input?.saturating_sub(previous.net_input?)
                                                / refresh_interval.as_secs().max(1);
                                        let output = current
                                            .net_output?
                                            .saturating_sub(previous.net_output?)
                                            / refresh_interval.as_secs().max(1);
                                        Some((id.clone(), (input, output)))
                                    })
                                    .collect();
                                this.container_metrics = stats.into_iter().collect();
                                cx.notify();
                            })
                            .is_ok();
                        if !keep_running {
                            break;
                        }
                    }
                }
            }
        })
        .detach();

        Self {
            connection_manager,
            settings: settings.clone(),
            window_frame_draft: settings.window_frame_mode,
            window_start_maximized_draft: settings.is_maximized,
            window_rounded_corners_draft: settings.rounded_window_corners,
            active_tab: PanelTab::Containers,
            sidebar_collapsed: window.bounds().size.width < px(880.0),
            selected_item: SelectedItem::None,
            details_tab: DetailTab::Overview,
            only_running: false,
            container_sort_by_image: settings.panels.containers.sort_attribute
                == containerium_core::settings::ContainersSortAttribute::Image,
            container_sort_descending: settings.panels.containers.sort_direction
                == containerium_core::settings::SortDirection::Desc,
            container_grid_view: settings.panels.containers.view
                == containerium_core::settings::ContainersViewMode::Grid,
            container_running_first: settings.panels.containers.show_running_first,
            pods_sort_descending: settings.panels.pods.sort_direction
                == containerium_core::settings::SortDirection::Desc,
            images_sort_by_tag: settings.panels.images.sort_attribute
                == containerium_core::settings::ImagesSortAttribute::Tag,
            images_sort_descending: settings.panels.images.sort_direction
                == containerium_core::settings::SortDirection::Desc,
            volumes_sort_by_age: settings.panels.volumes.sort_attribute
                == containerium_core::settings::VolumesSortAttribute::Age,
            volumes_sort_descending: settings.panels.volumes.sort_direction
                == containerium_core::settings::SortDirection::Desc,
            search_input,
            image_search_input,
            image_registry_input,
            container_stats: None,
            container_top: None,
            container_metrics: HashMap::new(),
            container_network_rates: HashMap::new(),
            log_viewer: None,
            terminal_view: None,
            inspect_viewer: None,
            _subscriptions: vec![
                mgr_sub,
                search_sub,
                image_search_sub,
                image_search_enter_sub,
                registry_sub,
                appearance_sub,
                layout_sub,
            ],
            _client_sub: None,
        }
    }

    fn persist_settings(&self, cx: &mut Context<Self>) {
        let settings = self.settings.clone();
        let _ = settings.save();
        self.connection_manager.update(cx, |manager, _| {
            *manager.settings_mut() = settings;
        });
    }

    fn switch_details_tab(
        &mut self,
        tab: DetailTab,
        client: Entity<ClientEntity>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.details_tab = tab;
        let engine = client.read(cx).engine().clone();
        match tab {
            DetailTab::Overview => {}
            DetailTab::Logs => {
                if self.log_viewer.is_none()
                    && let SelectedItem::Container(ref cid) = self.selected_item
                {
                    let cid = cid.clone();
                    let show_timestamps = self.settings.show_log_timestamps;
                    self.log_viewer =
                        Some(cx.new(|cx| {
                            LogViewerEntity::new(engine, cid, show_timestamps, window, cx)
                        }));
                }
            }
            DetailTab::Terminal => {
                if self.terminal_view.is_none()
                    && let SelectedItem::Container(ref cid) = self.selected_item
                {
                    let cid = cid.clone();
                    self.terminal_view =
                        Some(cx.new(|cx| TerminalEntity::new(engine, cid, window, cx)));
                }
            }
            DetailTab::Processes => {
                if let SelectedItem::Container(ref cid) = self.selected_item {
                    self.fetch_monitoring(client.clone(), cid.clone(), cx);
                }
            }
            DetailTab::Inspect => {
                if self.inspect_viewer.is_none() {
                    let target = match &self.selected_item {
                        SelectedItem::Container(id) => Some(InspectTarget::Container(id.clone())),
                        SelectedItem::Pod(id) => Some(InspectTarget::Pod(id.clone())),
                        SelectedItem::Image(id) => Some(InspectTarget::Image(id.clone())),
                        SelectedItem::Volume(name) => Some(InspectTarget::Volume(name.clone())),
                        SelectedItem::None => None,
                    };
                    if let Some(t) = target {
                        self.inspect_viewer =
                            Some(cx.new(|cx| InspectViewerEntity::new(engine, t, window, cx)));
                    }
                }
            }
            DetailTab::History => {
                if let SelectedItem::Image(ref id) = self.selected_item {
                    let id = id.clone();
                    client.update(cx, |client, cx| client.load_image_history(id, cx));
                }
            }
        }
        cx.notify();
    }

    fn fetch_monitoring(
        &mut self,
        client: Entity<ClientEntity>,
        cid: String,
        cx: &mut Context<Self>,
    ) {
        let engine = client.read(cx).engine().clone();
        cx.spawn(async move |this, cx| {
            let stats = ClientEntity::fetch_container_stats(engine.clone(), cid.clone())
                .await
                .ok()
                .flatten();
            let top = ClientEntity::fetch_container_top(engine, cid)
                .await
                .ok()
                .flatten();

            let _ = this.update(cx, |this, cx| {
                this.container_stats = stats;
                this.container_top = top;
                cx.notify();
            });
        })
        .detach();
    }

    fn render_sidebar(
        &self,
        client: &Entity<ClientEntity>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let client_ref = client.read(cx);
        let containers_count = client_ref
            .containers()
            .iter()
            .filter(|container| !pages::container_summary(container).is_infra)
            .count();
        let pods_count = client_ref.pods().len();
        let images_count = client_ref.images().len();
        let volumes_count = client_ref.volumes().len();
        let ongoing_actions = client_ref.ongoing_actions_count();
        let total_actions = client_ref.actions().len();
        let supports_pods = client_ref.capabilities().pods;
        let manager = self.connection_manager.clone();
        let connection_list: Vec<(String, String, String, bool)> = manager
            .read(cx)
            .connections()
            .iter()
            .map(|(uuid, info)| {
                (
                    uuid.clone(),
                    info.name.clone(),
                    info.url.clone(),
                    manager.read(cx).active_uuid() == Some(uuid.as_str()),
                )
            })
            .collect();
        let this_entity = cx.entity();

        let mut items = vec![
            crate::ui::components::sidebar::SidebarItem::new(
                "containers",
                gettext("Containers"),
                IconName::HardDrive,
                self.active_tab == PanelTab::Containers,
                Some(containers_count),
                {
                    let view = this_entity.clone();
                    move |_, cx| {
                        view.update(cx, |app, cx| {
                            app.active_tab = PanelTab::Containers;
                            app.selected_item = SelectedItem::None;
                            cx.notify();
                        })
                    }
                },
            ),
            crate::ui::components::sidebar::SidebarItem::new(
                "images",
                gettext("Images"),
                IconName::GalleryVerticalEnd,
                self.active_tab == PanelTab::Images,
                Some(images_count),
                {
                    let view = this_entity.clone();
                    move |_, cx| {
                        view.update(cx, |app, cx| {
                            app.active_tab = PanelTab::Images;
                            app.selected_item = SelectedItem::None;
                            cx.notify();
                        })
                    }
                },
            ),
            crate::ui::components::sidebar::SidebarItem::new(
                "image-search",
                gettext("Search Images"),
                IconName::Search,
                self.active_tab == PanelTab::ImageSearch,
                None,
                {
                    let view = this_entity.clone();
                    move |_, cx| {
                        view.update(cx, |app, cx| {
                            app.active_tab = PanelTab::ImageSearch;
                            app.selected_item = SelectedItem::None;
                            cx.notify();
                        })
                    }
                },
            ),
            crate::ui::components::sidebar::SidebarItem::new(
                "volumes",
                gettext("Volumes"),
                IconName::FolderClosed,
                self.active_tab == PanelTab::Volumes,
                Some(volumes_count),
                {
                    let view = this_entity.clone();
                    move |_, cx| {
                        view.update(cx, |app, cx| {
                            app.active_tab = PanelTab::Volumes;
                            app.selected_item = SelectedItem::None;
                            cx.notify();
                        })
                    }
                },
            ),
            crate::ui::components::sidebar::SidebarItem::new(
                "actions",
                gettext("Actions"),
                IconName::Bell,
                self.active_tab == PanelTab::Actions,
                Some(if ongoing_actions > 0 {
                    ongoing_actions
                } else {
                    total_actions
                }),
                {
                    let view = this_entity.clone();
                    move |_, cx| {
                        view.update(cx, |app, cx| {
                            app.active_tab = PanelTab::Actions;
                            app.selected_item = SelectedItem::None;
                            cx.notify();
                        })
                    }
                },
            ),
            crate::ui::components::sidebar::SidebarItem::new(
                "engine-info",
                gettext("Engine Info"),
                IconName::Info,
                self.active_tab == PanelTab::Info,
                None,
                {
                    let view = this_entity.clone();
                    move |_, cx| {
                        view.update(cx, |app, cx| {
                            app.active_tab = PanelTab::Info;
                            app.selected_item = SelectedItem::None;
                            cx.notify();
                        })
                    }
                },
            ),
            crate::ui::components::sidebar::SidebarItem::new(
                "settings",
                gettext("Settings"),
                IconName::Settings2,
                self.active_tab == PanelTab::Settings,
                None,
                {
                    let view = this_entity.clone();
                    move |_, cx| {
                        view.update(cx, |app, cx| {
                            app.active_tab = PanelTab::Settings;
                            app.selected_item = SelectedItem::None;
                            cx.notify();
                        })
                    }
                },
            ),
        ];
        if supports_pods {
            items.insert(
                1,
                crate::ui::components::sidebar::SidebarItem::new(
                    "pods",
                    gettext("Pods"),
                    IconName::Network,
                    self.active_tab == PanelTab::Pods,
                    Some(pods_count),
                    {
                        let view = this_entity.clone();
                        move |_, cx| {
                            view.update(cx, |app, cx| {
                                app.active_tab = PanelTab::Pods;
                                app.selected_item = SelectedItem::None;
                                cx.notify();
                            })
                        }
                    },
                ),
            );
        }

        let connection_items = connection_list
            .into_iter()
            .map(|(uuid, name, url, active)| {
                let connect_manager = manager.clone();
                let edit_manager = manager.clone();
                let remove_manager = manager.clone();
                let connect_uuid = uuid.clone();
                let edit_uuid = uuid.clone();
                let remove_uuid = uuid.clone();
                let edit_name = name.clone();
                crate::ui::components::sidebar::SidebarConnection::new(
                    uuid,
                    name.clone(),
                    active,
                    move |_, cx| {
                        connect_manager.update(cx, |manager, cx| {
                            manager.connect_by_uuid(&connect_uuid, cx);
                        })
                    },
                    move |window, cx| {
                        welcome::open_edit_connection_dialog(
                            edit_manager.clone(),
                            edit_uuid.clone(),
                            edit_name.clone(),
                            url.clone(),
                            window,
                            cx,
                        )
                    },
                    move |_, cx| {
                        remove_manager.update(cx, |manager, cx| {
                            manager.remove_connection(&remove_uuid, cx);
                        })
                    },
                )
            })
            .collect();

        let add_connection_manager = manager.clone();
        let refresh_client = client.clone();
        let footer_actions = vec![
            crate::ui::components::sidebar::SidebarFooterAction::new(
                "sidebar-add-connection",
                gettext("Add Connection"),
                IconName::Plus,
                true,
                move |window, cx| {
                    welcome::open_new_connection_dialog(add_connection_manager.clone(), window, cx)
                },
            ),
            crate::ui::components::sidebar::SidebarFooterAction::new(
                "sidebar-refresh",
                gettext("Refresh"),
                IconName::RefreshCw,
                false,
                move |_, cx| refresh_client.update(cx, |client, cx| client.refresh(cx)),
            ),
        ];

        crate::ui::components::sidebar::sidebar(
            self.sidebar_collapsed,
            items,
            connection_items,
            footer_actions,
        )
    }

    pub(super) fn render_active_panel(
        &self,
        this_entity: Entity<Self>,
        client: Entity<ClientEntity>,
        on_select: impl Fn(SelectedItem, &mut App) + Clone + 'static,
        cx: &App,
    ) -> AnyElement {
        match self.active_tab {
            PanelTab::Containers => pages::render_containers_panel(
                this_entity.clone(),
                client.clone(),
                &self.container_metrics,
                &self.container_network_rates,
                &self.search_input,
                self.only_running,
                self.container_sort_by_image,
                self.container_sort_descending,
                self.container_grid_view,
                self.container_running_first,
                {
                    let view = this_entity.clone();
                    move |cx| {
                        view.update(cx, |v, cx| {
                            v.only_running = !v.only_running;
                            cx.notify();
                        });
                    }
                },
                {
                    let view = this_entity.clone();
                    move |cx| {
                        view.update(cx, |v, cx| {
                            v.container_sort_by_image = !v.container_sort_by_image;
                            v.settings.panels.containers.sort_attribute =
                                if v.container_sort_by_image {
                                    containerium_core::settings::ContainersSortAttribute::Image
                                } else {
                                    containerium_core::settings::ContainersSortAttribute::Name
                                };
                            v.persist_settings(cx);
                            cx.notify();
                        });
                    }
                },
                {
                    let view = this_entity.clone();
                    move |cx| {
                        view.update(cx, |v, cx| {
                            v.container_sort_descending = !v.container_sort_descending;
                            v.settings.panels.containers.sort_direction =
                                if v.container_sort_descending {
                                    containerium_core::settings::SortDirection::Desc
                                } else {
                                    containerium_core::settings::SortDirection::Asc
                                };
                            v.persist_settings(cx);
                            cx.notify();
                        });
                    }
                },
                {
                    let view = this_entity.clone();
                    move |cx| {
                        view.update(cx, |v, cx| {
                            v.container_grid_view = !v.container_grid_view;
                            v.settings.panels.containers.view = if v.container_grid_view {
                                containerium_core::settings::ContainersViewMode::Grid
                            } else {
                                containerium_core::settings::ContainersViewMode::List
                            };
                            v.persist_settings(cx);
                            cx.notify();
                        });
                    }
                },
                {
                    let view = this_entity.clone();
                    move |cx| {
                        view.update(cx, |v, cx| {
                            v.container_running_first = !v.container_running_first;
                            v.settings.panels.containers.show_running_first =
                                v.container_running_first;
                            v.persist_settings(cx);
                            cx.notify();
                        });
                    }
                },
                on_select,
                cx,
            )
            .into_any_element(),
            PanelTab::Pods => pages::render_pods_panel(
                this_entity.clone(),
                client.clone(),
                self.pods_sort_descending,
                {
                    let view = this_entity.clone();
                    move |cx| {
                        view.update(cx, |v, cx| {
                            v.pods_sort_descending = !v.pods_sort_descending;
                            v.settings.panels.pods.sort_direction = if v.pods_sort_descending {
                                containerium_core::settings::SortDirection::Desc
                            } else {
                                containerium_core::settings::SortDirection::Asc
                            };
                            v.persist_settings(cx);
                            cx.notify();
                        })
                    }
                },
                on_select,
                cx,
            )
            .into_any_element(),
            PanelTab::Images => pages::render_images_panel(
                this_entity.clone(),
                client.clone(),
                self.images_sort_by_tag,
                self.images_sort_descending,
                {
                    let view = this_entity.clone();
                    move |cx| {
                        view.update(cx, |v, cx| {
                            v.images_sort_by_tag = !v.images_sort_by_tag;
                            v.settings.panels.images.sort_attribute = if v.images_sort_by_tag {
                                containerium_core::settings::ImagesSortAttribute::Tag
                            } else {
                                containerium_core::settings::ImagesSortAttribute::Name
                            };
                            v.persist_settings(cx);
                            cx.notify();
                        })
                    }
                },
                {
                    let view = this_entity.clone();
                    move |cx| {
                        view.update(cx, |v, cx| {
                            v.images_sort_descending = !v.images_sort_descending;
                            v.settings.panels.images.sort_direction = if v.images_sort_descending {
                                containerium_core::settings::SortDirection::Desc
                            } else {
                                containerium_core::settings::SortDirection::Asc
                            };
                            v.persist_settings(cx);
                            cx.notify();
                        })
                    }
                },
                {
                    let view = this_entity.clone();
                    move |cx| {
                        view.update(cx, |v, cx| {
                            v.active_tab = PanelTab::ImageSearch;
                            cx.notify();
                        });
                    }
                },
                on_select,
                cx,
            )
            .into_any_element(),
            PanelTab::ImageSearch => pages::render_image_search_panel(
                client.clone(),
                &self.settings.image_search_registries,
                &self.image_search_input,
                cx,
            )
            .into_any_element(),
            PanelTab::Volumes => pages::render_volumes_panel(
                this_entity.clone(),
                client.clone(),
                self.volumes_sort_by_age,
                self.volumes_sort_descending,
                {
                    let view = this_entity.clone();
                    move |cx| {
                        view.update(cx, |v, cx| {
                            v.volumes_sort_by_age = !v.volumes_sort_by_age;
                            v.settings.panels.volumes.sort_attribute = if v.volumes_sort_by_age {
                                containerium_core::settings::VolumesSortAttribute::Age
                            } else {
                                containerium_core::settings::VolumesSortAttribute::Name
                            };
                            v.persist_settings(cx);
                            cx.notify();
                        })
                    }
                },
                {
                    let view = this_entity.clone();
                    move |cx| {
                        view.update(cx, |v, cx| {
                            v.volumes_sort_descending = !v.volumes_sort_descending;
                            v.settings.panels.volumes.sort_direction = if v.volumes_sort_descending
                            {
                                containerium_core::settings::SortDirection::Desc
                            } else {
                                containerium_core::settings::SortDirection::Asc
                            };
                            v.persist_settings(cx);
                            cx.notify();
                        })
                    }
                },
                on_select,
                cx,
            )
            .into_any_element(),
            PanelTab::Actions => {
                pages::render_activity_log_panel(client.clone(), cx).into_any_element()
            }
            PanelTab::Info => pages::render_info_panel(client.clone(), cx).into_any_element(),
            PanelTab::Settings => {
                let view = this_entity.clone();
                let mut manager_settings = self.connection_manager.read(cx).settings().clone();
                manager_settings.window_frame_mode = self.window_frame_draft;
                manager_settings.is_maximized = self.window_start_maximized_draft;
                manager_settings.rounded_window_corners = self.window_rounded_corners_draft;
                let toggle_view = this_entity.clone();
                pages::render_settings_panel(
                    &manager_settings,
                    &self.image_registry_input,
                    move |cx| {
                        view.update(cx, |app, cx| {
                            let raw = app.image_registry_input.read(cx).value().to_owned();
                            let mut registries = Vec::new();
                            for registry in raw.split(|c| c == ',' || c == '\n') {
                                let registry = registry
                                    .trim()
                                    .trim_end_matches('/')
                                    .trim_start_matches("https://")
                                    .trim_start_matches("http://")
                                    .to_lowercase();
                                if !registry.is_empty() && !registries.contains(&registry) {
                                    registries.push(registry);
                                }
                            }
                            app.settings.image_search_registries = registries;
                            app.persist_settings(cx);
                            cx.notify();
                        });
                    },
                    move |key, value, cx| {
                        toggle_view.update(cx, |app, cx| {
                            match key {
                                "show_log_timestamps" => {
                                    app.settings.show_log_timestamps = value;
                                    if let Some(log_viewer) = app.log_viewer.clone() {
                                        log_viewer.update(cx, |logs, cx| {
                                            logs.set_show_timestamps(value, cx)
                                        });
                                    }
                                }
                                _ => return,
                            }
                            app.persist_settings(cx);
                            cx.notify();
                        });
                    },
                    {
                        let refresh_view = this_entity.clone();
                        move |seconds, cx| {
                            refresh_view.update(cx, |app, cx| {
                                app.settings.resource_refresh_interval_secs = seconds;
                                app.persist_settings(cx);
                                cx.notify();
                            });
                        }
                    },
                    {
                        let maximized_view = this_entity.clone();
                        move |maximized, cx| {
                            maximized_view.update(cx, |app, cx| {
                                app.window_start_maximized_draft = maximized;
                                cx.notify();
                            });
                        }
                    },
                    {
                        let frame_view = this_entity.clone();
                        move |mode, cx| {
                            frame_view.update(cx, |app, cx| {
                                app.window_frame_draft = mode;
                                cx.notify();
                            });
                        }
                    },
                    {
                        let corners_view = this_entity.clone();
                        move |rounded, cx| {
                            corners_view.update(cx, |app, cx| {
                                app.window_rounded_corners_draft = rounded;
                                cx.notify();
                            });
                        }
                    },
                    {
                        let apply_view = this_entity.clone();
                        move |window, cx| {
                            let rounded = apply_view.update(cx, |app, cx| {
                                app.settings.window_frame_mode = app.window_frame_draft;
                                app.settings.is_maximized = app.window_start_maximized_draft;
                                app.settings.rounded_window_corners =
                                    app.window_rounded_corners_draft;
                                app.persist_settings(cx);
                                window.push_notification(
                                    Notification::success(gettext(
                                        "Window settings saved. Corner rounding updates now; frame and startup options apply after restart.",
                                    )),
                                    cx,
                                );
                                cx.notify();
                                app.window_rounded_corners_draft
                            });
                            crate::theme::set_window_rounding(rounded, cx);
                        }
                    },
                    {
                        let theme_view = this_entity.clone();
                        move |mode, window, cx| {
                            theme_view.update(cx, |app, cx| {
                                app.settings.theme_mode = mode;
                                app.persist_settings(cx);
                                crate::theme::apply(mode, Some(window), cx);
                                crate::theme::set_window_rounding(
                                    app.settings.rounded_window_corners,
                                    cx,
                                );
                                cx.notify();
                            });
                        }
                    },
                    cx,
                )
                .into_any_element()
            }
        }
        .into_any_element()
    }

    fn render_body(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mgr = self.connection_manager.read(cx);

        if let Some(client) = mgr.client().cloned() {
            let this_entity = cx.entity();

            let main_area = if self.selected_item != SelectedItem::None {
                let back_view = this_entity.clone();
                let switch_view = this_entity.clone();
                let switch_client = client.clone();
                let monitor_view = this_entity.clone();
                let monitor_client = client.clone();
                let network_rates = match &self.selected_item {
                    SelectedItem::Container(id) => self.container_network_rates.get(id).copied(),
                    _ => None,
                };

                let on_back = move |cx: &mut App| {
                    back_view.update(cx, |v, cx| {
                        v.selected_item = SelectedItem::None;
                        v.details_tab = DetailTab::Overview;
                        v.container_stats = None;
                        v.container_top = None;
                        v.log_viewer = None;
                        v.terminal_view = None;
                        v.inspect_viewer = None;
                        cx.notify();
                    });
                };
                let on_switch = move |tab, window: &mut Window, cx: &mut App| {
                    switch_view.update(cx, |v, cx| {
                        v.switch_details_tab(tab, switch_client.clone(), window, cx);
                    });
                };
                match &self.selected_item {
                    SelectedItem::Container(id) => pages::containers::details::render_detail(
                        client.clone(),
                        id,
                        self.details_tab,
                        self.container_stats.as_ref(),
                        network_rates,
                        self.container_top.as_ref(),
                        self.log_viewer.as_ref(),
                        self.terminal_view.as_ref(),
                        self.inspect_viewer.as_ref(),
                        on_back,
                        on_switch,
                        move |cid, cx| {
                            monitor_view.update(cx, |v, cx| {
                                v.fetch_monitoring(monitor_client.clone(), cid, cx);
                            });
                        },
                        cx,
                    )
                    .into_any_element(),
                    SelectedItem::Pod(id) => pages::pods::details::render_detail(
                        client.clone(),
                        id,
                        self.details_tab,
                        self.inspect_viewer.as_ref(),
                        on_back,
                        on_switch,
                        cx,
                    )
                    .into_any_element(),
                    SelectedItem::Image(id) => pages::images::details::render_detail(
                        client.clone(),
                        id,
                        self.details_tab,
                        self.inspect_viewer.as_ref(),
                        on_back,
                        on_switch,
                        cx,
                    )
                    .into_any_element(),
                    SelectedItem::Volume(name) => pages::volumes::details::render_detail(
                        client.clone(),
                        name,
                        self.details_tab,
                        self.inspect_viewer.as_ref(),
                        on_back,
                        on_switch,
                        cx,
                    )
                    .into_any_element(),
                    SelectedItem::None => div().into_any_element(),
                }
            } else {
                let on_select = {
                    let view = this_entity.clone();
                    let client_for_sel = client.clone();
                    move |item: SelectedItem, cx: &mut App| {
                        view.update(cx, |v, cx| {
                            v.details_tab = DetailTab::Overview;
                            v.container_stats = None;
                            v.container_top = None;
                            v.log_viewer = None;
                            v.terminal_view = None;
                            v.inspect_viewer = None;
                            if let SelectedItem::Container(ref cid) = item {
                                v.fetch_monitoring(client_for_sel.clone(), cid.clone(), cx);
                            }
                            v.selected_item = item;
                            cx.notify();
                        });
                    }
                };

                self.render_active_panel(this_entity.clone(), client.clone(), on_select, cx)
            };

            h_flex()
                .flex_1()
                .size_full()
                .child(self.render_sidebar(&client, cx))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .size_full()
                        .flex()
                        .justify_center()
                        .child(main_area),
                )
                .into_any_element()
        } else if mgr.connecting_uuid().is_some() {
            div()
                .flex()
                .flex_1()
                .size_full()
                .min_w_0()
                .min_h_0()
                .items_center()
                .justify_center()
                .gap(px(12.0))
                .child(Spinner::new())
                .child(SharedString::from(gettext("Connecting...")))
                .into_any_element()
        } else {
            welcome::render_welcome_page(self.connection_manager.clone(), cx).into_any_element()
        }
    }
}

impl Render for PodsApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let connected = self.connection_manager.read(cx).client().is_some();
        let body = self.render_body(cx).into_any_element();
        if !connected {
            if matches!(
                window.window_decorations(),
                gpui::Decorations::Client { .. }
            ) {
                return v_flex()
                    .size_full()
                    .child(containerium_titlebar(false, None))
                    .child(body)
                    .into_any_element();
            }
            return body;
        }

        let sidebar_view = cx.entity();
        let custom_frame = matches!(
            window.window_decorations(),
            gpui::Decorations::Client { .. }
        );
        let titlebar_sidebar_view = sidebar_view.clone();
        let titlebar_sidebar_toggle: std::rc::Rc<dyn Fn(&mut Window, &mut App)> =
            std::rc::Rc::new(move |_, cx| {
                titlebar_sidebar_view.update(cx, |app, cx| {
                    app.sidebar_collapsed = !app.sidebar_collapsed;
                    cx.notify();
                });
            });
        let custom_titlebar =
            containerium_titlebar(self.sidebar_collapsed, Some(titlebar_sidebar_toggle));
        let shell = v_flex()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .when(!custom_frame, |shell| {
                shell.child(
                    h_flex()
                        .w_full()
                        .h(px(40.0))
                        .flex_shrink_0()
                        .child(crate::ui::components::sidebar::sidebar_header(
                            self.sidebar_collapsed,
                            cx.theme().border,
                            *cx.theme().tokens.sidebar,
                            move |_, cx| {
                                sidebar_view.update(cx, |app, cx| {
                                    app.sidebar_collapsed = !app.sidebar_collapsed;
                                    cx.notify();
                                });
                            },
                        ))
                        .child(
                            h_flex()
                                .flex_1()
                                .min_w_0()
                                .h_full()
                                .items_center()
                                .justify_center()
                                .border_b_1()
                                .border_color(cx.theme().border)
                                .child(div().text_sm().font_semibold().child("Containerium")),
                        ),
                )
            })
            .child(div().flex_1().min_h_0().size_full().child(body));

        if custom_frame {
            v_flex()
                .size_full()
                .child(custom_titlebar)
                .child(shell)
                .into_any_element()
        } else {
            shell.into_any_element()
        }
    }
}

pub fn open_main_window(settings: AppSettings, cx: &mut App) {
    let bounds = gpui::Bounds::centered(None, gpui::size(px(900.0), px(600.0)), cx);
    let window_bounds = if settings.is_maximized {
        gpui::WindowBounds::Maximized(bounds)
    } else {
        gpui::WindowBounds::Windowed(bounds)
    };
    let window_decorations = if cfg!(target_os = "linux") {
        Some(match settings.window_frame_mode {
            AppWindowFrameMode::System => WindowDecorations::Server,
            AppWindowFrameMode::Containerium => WindowDecorations::Client,
        })
    } else {
        None
    };

    let window_options = gpui::WindowOptions {
        window_bounds: Some(window_bounds),
        window_min_size: Some(gpui::size(px(720.0), px(480.0))),
        window_decorations,
        titlebar: Some(TitleBar::title_bar_options()),
        app_owns_titlebar_drag: settings.window_frame_mode == AppWindowFrameMode::Containerium
            && cfg!(target_os = "linux"),
        app_id: Some("io.github.masyaaz.Containerium".to_owned()),
        icon: Some(Arc::new(
            image::load_from_memory(include_bytes!("../../../data/icons/containerium.png"))
                .expect("embedded Containerium icon should be valid")
                .into_rgba8(),
        )),
        ..Default::default()
    };

    cx.open_window(window_options, |window, cx| {
        let app_view = cx.new(|cx| PodsApp::new(settings, window, cx));
        cx.new(|cx| Root::new(app_view, window, cx))
    })
    .detach();
}
