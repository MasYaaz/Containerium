mod components;
mod details;
mod dialogs;
mod log_inspect;
mod panels;
mod terminal;
mod welcome;

use std::collections::HashMap;
use std::time::Duration;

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
use gpui::div;
use gpui::prelude::*;
use gpui::px;
use gpui_component::ActiveTheme;
use gpui_component::IconName;
use gpui_component::Root;
use gpui_component::Sizable;
use gpui_component::StyledExt;
use gpui_component::Theme;
use gpui_component::ThemeMode;
use gpui_component::TitleBar;
use gpui_component::WindowExt;
use gpui_component::button::Button;
use gpui_component::button::ButtonVariants;
use gpui_component::h_flex;
use gpui_component::input::InputState;
use gpui_component::notification::Notification;
use gpui_component::sidebar::Sidebar;
use gpui_component::sidebar::SidebarCollapsible;
use gpui_component::sidebar::SidebarGroup;
use gpui_component::sidebar::SidebarMenu;
use gpui_component::sidebar::SidebarMenuItem;
use gpui_component::sidebar::SidebarToggleButton;
use gpui_component::spinner::Spinner;
use gpui_component::v_flex;
use pods_core::i18n::gettext;
use pods_core::settings::AppSettings;
use pods_engine::dto;

use crate::state::ClientEntity;
use crate::state::ClientEvent;
use crate::state::ConnectionManagerEntity;
use crate::state::ConnectionManagerEvent;

use self::components::count_badge;
use self::details::DetailsTab;
use self::log_inspect::InspectTarget;
use self::log_inspect::InspectViewerEntity;
use self::log_inspect::LogViewerEntity;
use self::panels::PanelTab;
use self::panels::SelectedItem;
use self::terminal::TerminalEntity;

pub struct PodsApp {
    connection_manager: Entity<ConnectionManagerEntity>,
    settings: AppSettings,
    active_tab: PanelTab,
    sidebar_collapsed: bool,
    selected_item: SelectedItem,
    details_tab: DetailsTab,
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
        let registry_sub = cx.observe(&image_registry_input, |_, _, cx| cx.notify());
        let appearance_sub = cx.observe_window_appearance(window, |this, window, cx| {
            if this.settings.theme_mode == pods_core::settings::AppThemeMode::System {
                Theme::sync_system_appearance(Some(window), cx);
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
                    this.details_tab = DetailsTab::Overview;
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
                cx.background_executor().timer(Duration::from_secs(5)).await;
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
                                                / 5;
                                        let output = current
                                            .net_output?
                                            .saturating_sub(previous.net_output?)
                                            / 5;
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
            active_tab: PanelTab::Containers,
            sidebar_collapsed: window.bounds().size.width < px(880.0),
            selected_item: SelectedItem::None,
            details_tab: DetailsTab::Overview,
            only_running: false,
            container_sort_by_image: settings.panels.containers.sort_attribute
                == pods_core::settings::ContainersSortAttribute::Image,
            container_sort_descending: settings.panels.containers.sort_direction
                == pods_core::settings::SortDirection::Desc,
            container_grid_view: settings.panels.containers.view
                == pods_core::settings::ContainersViewMode::Grid,
            container_running_first: settings.panels.containers.show_running_first,
            pods_sort_descending: settings.panels.pods.sort_direction
                == pods_core::settings::SortDirection::Desc,
            images_sort_by_tag: settings.panels.images.sort_attribute
                == pods_core::settings::ImagesSortAttribute::Tag,
            images_sort_descending: settings.panels.images.sort_direction
                == pods_core::settings::SortDirection::Desc,
            volumes_sort_by_age: settings.panels.volumes.sort_attribute
                == pods_core::settings::VolumesSortAttribute::Age,
            volumes_sort_descending: settings.panels.volumes.sort_direction
                == pods_core::settings::SortDirection::Desc,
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
        tab: DetailsTab,
        client: Entity<ClientEntity>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.details_tab = tab;
        let engine = client.read(cx).engine().clone();
        match tab {
            DetailsTab::Overview => {}
            DetailsTab::Logs => {
                if self.log_viewer.is_none()
                    && let SelectedItem::Container(ref cid) = self.selected_item
                {
                    let cid = cid.clone();
                    self.log_viewer =
                        Some(cx.new(|cx| LogViewerEntity::new(engine, cid, window, cx)));
                }
            }
            DetailsTab::Terminal => {
                if self.terminal_view.is_none()
                    && let SelectedItem::Container(ref cid) = self.selected_item
                {
                    let cid = cid.clone();
                    self.terminal_view =
                        Some(cx.new(|cx| TerminalEntity::new(engine, cid, window, cx)));
                }
            }
            DetailsTab::Inspect => {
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
            DetailsTab::History => {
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
            .filter(|container| !panels::container_summary(container).is_infra)
            .count();
        let pods_count = client_ref.pods().len();
        let images_count = client_ref.images().len();
        let volumes_count = client_ref.volumes().len();
        let ongoing_actions = client_ref.ongoing_actions_count();
        let total_actions = client_ref.actions().len();
        let supports_pods = client_ref.capabilities().pods;
        let count_badge_color = cx.theme().red;

        let mgr = self.connection_manager.clone();
        let connections: Vec<(String, String, String, bool)> = mgr
            .read(cx)
            .connections()
            .iter()
            .map(|(uuid, info)| {
                (
                    uuid.clone(),
                    info.name.clone(),
                    info.url.clone(),
                    mgr.read(cx).active_uuid() == Some(uuid.as_str()),
                )
            })
            .collect();

        let this_entity = cx.entity();

        let mut nav_menu = SidebarMenu::new().child(
            SidebarMenuItem::new(gettext("Containers"))
                .icon(IconName::HardDrive)
                .active(self.active_tab == PanelTab::Containers)
                .suffix(move |_, _| count_badge(containers_count, count_badge_color))
                .on_click({
                    let view = this_entity.clone();
                    move |_, _, cx| {
                        view.update(cx, |v, cx| {
                            v.active_tab = PanelTab::Containers;
                            v.selected_item = SelectedItem::None;
                            cx.notify();
                        });
                    }
                }),
        );

        if supports_pods {
            nav_menu = nav_menu.child(
                SidebarMenuItem::new(gettext("Pods"))
                    .icon(IconName::Network)
                    .active(self.active_tab == PanelTab::Pods)
                    .suffix(move |_, _| count_badge(pods_count, count_badge_color))
                    .on_click({
                        let view = this_entity.clone();
                        move |_, _, cx| {
                            view.update(cx, |v, cx| {
                                v.active_tab = PanelTab::Pods;
                                v.selected_item = SelectedItem::None;
                                cx.notify();
                            });
                        }
                    }),
            );
        }

        nav_menu = nav_menu
            .child(
                SidebarMenuItem::new(gettext("Images"))
                    .icon(IconName::GalleryVerticalEnd)
                    .active(self.active_tab == PanelTab::Images)
                    .suffix(move |_, _| count_badge(images_count, count_badge_color))
                    .on_click({
                        let view = this_entity.clone();
                        move |_, _, cx| {
                            view.update(cx, |v, cx| {
                                v.active_tab = PanelTab::Images;
                                v.selected_item = SelectedItem::None;
                                cx.notify();
                            });
                        }
                    }),
            )
            .child(
                SidebarMenuItem::new(gettext("Search Images"))
                    .icon(IconName::Search)
                    .active(self.active_tab == PanelTab::ImageSearch)
                    .on_click({
                        let view = this_entity.clone();
                        move |_, _, cx| {
                            view.update(cx, |v, cx| {
                                v.active_tab = PanelTab::ImageSearch;
                                v.selected_item = SelectedItem::None;
                                cx.notify();
                            });
                        }
                    }),
            )
            .child(
                SidebarMenuItem::new(gettext("Volumes"))
                    .icon(IconName::FolderClosed)
                    .active(self.active_tab == PanelTab::Volumes)
                    .suffix(move |_, _| count_badge(volumes_count, count_badge_color))
                    .on_click({
                        let view = this_entity.clone();
                        move |_, _, cx| {
                            view.update(cx, |v, cx| {
                                v.active_tab = PanelTab::Volumes;
                                v.selected_item = SelectedItem::None;
                                cx.notify();
                            });
                        }
                    }),
            )
            .child(
                SidebarMenuItem::new(gettext("Actions"))
                    .icon(IconName::Bell)
                    .active(self.active_tab == PanelTab::Actions)
                    .suffix(move |_, _| {
                        count_badge(
                            if ongoing_actions > 0 {
                                ongoing_actions
                            } else {
                                total_actions
                            },
                            count_badge_color,
                        )
                    })
                    .on_click({
                        let view = this_entity.clone();
                        move |_, _, cx| {
                            view.update(cx, |v, cx| {
                                v.active_tab = PanelTab::Actions;
                                v.selected_item = SelectedItem::None;
                                cx.notify();
                            });
                        }
                    }),
            )
            .child(
                SidebarMenuItem::new(gettext("Engine Info"))
                    .icon(IconName::Info)
                    .active(self.active_tab == PanelTab::Info)
                    .on_click({
                        let view = this_entity.clone();
                        move |_, _, cx| {
                            view.update(cx, |v, cx| {
                                v.active_tab = PanelTab::Info;
                                v.selected_item = SelectedItem::None;
                                cx.notify();
                            });
                        }
                    }),
            )
            .child(
                SidebarMenuItem::new(gettext("Settings"))
                    .icon(IconName::Settings2)
                    .active(self.active_tab == PanelTab::Settings)
                    .on_click({
                        let view = this_entity.clone();
                        move |_, _, cx| {
                            view.update(cx, |v, cx| {
                                v.active_tab = PanelTab::Settings;
                                v.selected_item = SelectedItem::None;
                                cx.notify();
                            });
                        }
                    }),
            );

        let mut conn_menu = SidebarMenu::new();
        for (uuid, name, url, active) in connections {
            let mgr_click = mgr.clone();
            let mgr_remove = mgr.clone();
            let mgr_edit = mgr.clone();
            let remove_uuid = uuid.clone();
            let edit_uuid = uuid.clone();
            let edit_name = name.clone();
            let edit_url = url.clone();
            let menu_name = name.clone();
            conn_menu = conn_menu.child(
                SidebarMenuItem::new(menu_name)
                    .icon(IconName::Network)
                    .active(active)
                    .suffix(move |_, _| {
                        let manager = mgr_remove.clone();
                        let uuid = remove_uuid.clone();
                        let edit_manager = mgr_edit.clone();
                        let edit_uuid = edit_uuid.clone();
                        let edit_name = edit_name.clone();
                        let edit_url = edit_url.clone();
                        h_flex()
                            .gap(px(3.0))
                            .child(
                                Button::new(format!("edit-connection-{}", edit_uuid))
                                    .ghost()
                                    .xsmall()
                                    .icon(IconName::Settings2)
                                    .accessibility_label(gettext("Edit connection"))
                                    .on_click(move |_, window, cx| {
                                        cx.stop_propagation();
                                        welcome::open_edit_connection_dialog(
                                            edit_manager.clone(),
                                            edit_uuid.clone(),
                                            edit_name.clone(),
                                            edit_url.clone(),
                                            window,
                                            cx,
                                        );
                                    }),
                            )
                            .child(
                                Button::new(format!("remove-connection-{uuid}"))
                                    .ghost()
                                    .xsmall()
                                    .icon(gpui_kit_assets::IconName::Trash)
                                    .accessibility_label(gettext("Remove connection"))
                                    .on_click(move |_, _, cx| {
                                        cx.stop_propagation();
                                        manager.update(cx, |manager, cx| {
                                            manager.remove_connection(&uuid, cx)
                                        });
                                    }),
                            )
                    })
                    .on_click(move |_, _, cx| {
                        mgr_click.update(cx, |m, cx| m.connect_by_uuid(&uuid, cx));
                    }),
            );
        }

        let client_refresh = client.clone();
        let add_connection_manager = mgr.clone();
        let refresh_client = client_refresh.clone();
        let footer = if self.sidebar_collapsed {
            v_flex()
                .w_full()
                .items_center()
                .gap(px(6.0))
                .child(
                    Button::new("sidebar-new-conn-collapsed")
                        .outline()
                        .xsmall()
                        .w(px(28.0))
                        .h(px(28.0))
                        .icon(IconName::Plus)
                        .tooltip(gettext("Add Connection"))
                        .accessibility_label(gettext("Add Connection"))
                        .on_click(move |_, window, cx| {
                            welcome::open_new_connection_dialog(
                                add_connection_manager.clone(),
                                window,
                                cx,
                            );
                        }),
                )
                .child(
                    Button::new("sidebar-refresh-collapsed")
                        .ghost()
                        .xsmall()
                        .w(px(28.0))
                        .h(px(28.0))
                        .icon(IconName::RefreshCw)
                        .tooltip(gettext("Refresh"))
                        .accessibility_label(gettext("Refresh"))
                        .on_click(move |_, _, cx| {
                            refresh_client.update(cx, |client, cx| client.refresh(cx));
                        }),
                )
        } else {
            h_flex()
                .w_full()
                .gap(px(6.0))
                .child(
                    Button::new("sidebar-new-conn")
                        .outline()
                        .xsmall()
                        .flex_1()
                        .icon(IconName::Plus)
                        .label(gettext("Add Connection"))
                        .on_click(move |_, window, cx| {
                            welcome::open_new_connection_dialog(mgr.clone(), window, cx);
                        }),
                )
                .child(
                    Button::new("sidebar-refresh")
                        .ghost()
                        .xsmall()
                        .icon(IconName::RefreshCw)
                        .label(gettext("Refresh"))
                        .on_click(move |_, _, cx| {
                            client_refresh.update(cx, |client, cx| client.refresh(cx));
                        }),
                )
        };

        Sidebar::new("pods-sidebar")
            .collapsible(SidebarCollapsible::Icon)
            .collapsed(self.sidebar_collapsed)
            .child(SidebarGroup::new(gettext("Resources")).child(nav_menu))
            .child(SidebarGroup::new(gettext("Connections")).child(conn_menu))
            .footer(footer)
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

                details::render_details_view(
                    client.clone(),
                    &self.selected_item,
                    self.details_tab,
                    self.container_stats.as_ref(),
                    network_rates,
                    self.container_top.as_ref(),
                    self.log_viewer.as_ref(),
                    self.terminal_view.as_ref(),
                    self.inspect_viewer.as_ref(),
                    move |cx| {
                        back_view.update(cx, |v, cx| {
                            v.selected_item = SelectedItem::None;
                            v.details_tab = DetailsTab::Overview;
                            v.container_stats = None;
                            v.container_top = None;
                            v.log_viewer = None;
                            v.terminal_view = None;
                            v.inspect_viewer = None;
                            cx.notify();
                        });
                    },
                    move |tab, window, cx| {
                        switch_view.update(cx, |v, cx| {
                            v.switch_details_tab(tab, switch_client.clone(), window, cx);
                        });
                    },
                    move |cid, cx| {
                        monitor_view.update(cx, |v, cx| {
                            v.fetch_monitoring(monitor_client.clone(), cid, cx);
                        });
                    },
                    cx,
                )
                .into_any_element()
            } else {
                let on_select = {
                    let view = this_entity.clone();
                    let client_for_sel = client.clone();
                    move |item: SelectedItem, cx: &mut App| {
                        view.update(cx, |v, cx| {
                            v.details_tab = DetailsTab::Overview;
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

                match self.active_tab {
                    PanelTab::Containers => panels::render_containers_panel(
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
                                            pods_core::settings::ContainersSortAttribute::Image
                                        } else {
                                            pods_core::settings::ContainersSortAttribute::Name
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
                                            pods_core::settings::SortDirection::Desc
                                        } else {
                                            pods_core::settings::SortDirection::Asc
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
                                        pods_core::settings::ContainersViewMode::Grid
                                    } else {
                                        pods_core::settings::ContainersViewMode::List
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
                    PanelTab::Pods => panels::render_pods_panel(
                        this_entity.clone(),
                        client.clone(),
                        self.pods_sort_descending,
                        {
                            let view = this_entity.clone();
                            move |cx| {
                                view.update(cx, |v, cx| {
                                    v.pods_sort_descending = !v.pods_sort_descending;
                                    v.settings.panels.pods.sort_direction =
                                        if v.pods_sort_descending {
                                            pods_core::settings::SortDirection::Desc
                                        } else {
                                            pods_core::settings::SortDirection::Asc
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
                    PanelTab::Images => panels::render_images_panel(
                        this_entity.clone(),
                        client.clone(),
                        self.images_sort_by_tag,
                        self.images_sort_descending,
                        {
                            let view = this_entity.clone();
                            move |cx| {
                                view.update(cx, |v, cx| {
                                    v.images_sort_by_tag = !v.images_sort_by_tag;
                                    v.settings.panels.images.sort_attribute =
                                        if v.images_sort_by_tag {
                                            pods_core::settings::ImagesSortAttribute::Tag
                                        } else {
                                            pods_core::settings::ImagesSortAttribute::Name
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
                                    v.settings.panels.images.sort_direction =
                                        if v.images_sort_descending {
                                            pods_core::settings::SortDirection::Desc
                                        } else {
                                            pods_core::settings::SortDirection::Asc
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
                    PanelTab::ImageSearch => panels::render_image_search_panel(
                        client.clone(),
                        &self.settings.image_search_registries,
                        &self.image_search_input,
                        cx,
                    )
                    .into_any_element(),
                    PanelTab::Volumes => panels::render_volumes_panel(
                        this_entity.clone(),
                        client.clone(),
                        self.volumes_sort_by_age,
                        self.volumes_sort_descending,
                        {
                            let view = this_entity.clone();
                            move |cx| {
                                view.update(cx, |v, cx| {
                                    v.volumes_sort_by_age = !v.volumes_sort_by_age;
                                    v.settings.panels.volumes.sort_attribute =
                                        if v.volumes_sort_by_age {
                                            pods_core::settings::VolumesSortAttribute::Age
                                        } else {
                                            pods_core::settings::VolumesSortAttribute::Name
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
                                    v.settings.panels.volumes.sort_direction =
                                        if v.volumes_sort_descending {
                                            pods_core::settings::SortDirection::Desc
                                        } else {
                                            pods_core::settings::SortDirection::Asc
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
                        panels::render_actions_panel(client.clone(), cx).into_any_element()
                    }
                    PanelTab::Info => {
                        panels::render_info_panel(client.clone(), cx).into_any_element()
                    }
                    PanelTab::Settings => {
                        let view = this_entity.clone();
                        let manager_settings = self.connection_manager.read(cx).settings().clone();
                        let toggle_view = this_entity.clone();
                        panels::render_settings_panel(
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
                                        "prune_all_images" => app.settings.prune_all_images = value,
                                        "prune_external_images" => {
                                            app.settings.prune_external_images = value
                                        }
                                        "show_log_timestamps" => {
                                            app.settings.show_log_timestamps = value
                                        }
                                        "search_regex" => {
                                            app.settings.search_regex = value;
                                            app.settings.search_use_regex = value;
                                        }
                                        "search_case_sensitive" => {
                                            app.settings.search_case_sensitive = value
                                        }
                                        "search_whole_word" => {
                                            app.settings.search_whole_word = value
                                        }
                                        _ => return,
                                    }
                                    app.persist_settings(cx);
                                    cx.notify();
                                });
                            },
                            {
                                let theme_view = this_entity.clone();
                                move |mode, window, cx| {
                                    theme_view.update(cx, |app, cx| {
                                        app.settings.theme_mode = mode;
                                        app.persist_settings(cx);
                                        match mode {
                                            pods_core::settings::AppThemeMode::System => {
                                                Theme::sync_system_appearance(Some(window), cx)
                                            }
                                            pods_core::settings::AppThemeMode::Light => {
                                                Theme::change(ThemeMode::Light, None, cx)
                                            }
                                            pods_core::settings::AppThemeMode::Dark => {
                                                Theme::change(ThemeMode::Dark, None, cx)
                                            }
                                        }
                                        cx.notify();
                                    });
                                }
                            },
                            cx,
                        )
                        .into_any_element()
                    }
                }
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
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let connected = self.connection_manager.read(cx).client().is_some();
        let body = self.render_body(cx).into_any_element();
        if !connected {
            return body;
        }

        let view = cx.entity();
        let sidebar_width = if self.sidebar_collapsed {
            px(48.0)
        } else {
            px(255.0)
        };
        v_flex()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(
                h_flex()
                    .w_full()
                    .h(px(40.0))
                    .flex_shrink_0()
                    .child(
                        h_flex()
                            .w(sidebar_width)
                            .h_full()
                            .flex_shrink_0()
                            .items_center()
                            .px(px(12.0))
                            .border_r_1()
                            .border_color(cx.theme().border)
                            .bg(cx.theme().tokens.sidebar)
                            .child(
                                SidebarToggleButton::new()
                                    .collapsed(self.sidebar_collapsed)
                                    .accessibility_label(gettext("Toggle Sidebar"))
                                    .on_click(move |_, _, cx| {
                                        view.update(cx, |app, cx| {
                                            app.sidebar_collapsed = !app.sidebar_collapsed;
                                            cx.notify();
                                        });
                                    }),
                            ),
                    )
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
            .child(div().flex_1().min_h_0().size_full().child(body))
            .into_any_element()
    }
}

pub fn open_main_window(settings: AppSettings, cx: &mut App) {
    let bounds = gpui::Bounds::centered(
        None,
        gpui::size(
            px(settings.window_width.max(720) as f32),
            px(settings.window_height.max(480) as f32),
        ),
        cx,
    );

    let window_options = gpui::WindowOptions {
        window_bounds: Some(gpui::WindowBounds::Windowed(bounds)),
        window_min_size: Some(gpui::size(px(720.0), px(480.0))),
        titlebar: Some(TitleBar::title_bar_options()),
        ..Default::default()
    };

    cx.open_window(window_options, |window, cx| {
        let app_view = cx.new(|cx| PodsApp::new(settings, window, cx));
        cx.new(|cx| Root::new(app_view, window, cx))
    })
    .detach();
}
