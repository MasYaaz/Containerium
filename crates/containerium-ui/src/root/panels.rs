use gpui::AnyElement;

use super::*;

impl PodsApp {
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
                            v.settings.panels.images.sort_direction = if v.images_sort_descending {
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
                            v.settings.panels.volumes.sort_direction = if v.volumes_sort_descending
                            {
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
                pages::render_activity_log_panel(client.clone(), cx).into_any_element()
            }
            PanelTab::Info => pages::render_info_panel(client.clone(), cx).into_any_element(),
            PanelTab::Settings => {
                let view = this_entity.clone();
                let manager_settings = self.connection_manager.read(cx).settings().clone();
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
                                "prune_all_images" => app.settings.prune_all_images = value,
                                "prune_external_images" => {
                                    app.settings.prune_external_images = value
                                }
                                "show_log_timestamps" => app.settings.show_log_timestamps = value,
                                "search_regex" => {
                                    app.settings.search_regex = value;
                                    app.settings.search_use_regex = value;
                                }
                                "search_case_sensitive" => {
                                    app.settings.search_case_sensitive = value
                                }
                                "search_whole_word" => app.settings.search_whole_word = value,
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
                                crate::theme::apply(mode, Some(window), cx);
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
}
