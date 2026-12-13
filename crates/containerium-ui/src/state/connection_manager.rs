use std::path::PathBuf;

use containerium_core::domain::ConnectionInfo;
use containerium_core::i18n::gettext_f;
use containerium_core::rt::Promise;
use containerium_core::settings::AppSettings;
use containerium_engine::Engine;
use gpui::AppContext;
use gpui::Context;
use gpui::Entity;
use gpui::EventEmitter;
use indexmap::IndexMap;

use super::ClientEntity;

#[derive(Debug, Clone)]
pub enum ConnectionManagerEvent {
    ConnectionsChanged,
    ClientChanged,
    Error(String),
}

pub struct ConnectionManagerEntity {
    connections: IndexMap<String, ConnectionInfo>,
    active_uuid: Option<String>,
    connecting_uuid: Option<String>,
    client: Option<Entity<ClientEntity>>,
    settings: AppSettings,
}

impl EventEmitter<ConnectionManagerEvent> for ConnectionManagerEntity {}

impl ConnectionManagerEntity {
    pub fn new(settings: AppSettings, cx: &mut Context<Self>) -> Self {
        let mut manager = Self {
            connections: IndexMap::new(),
            active_uuid: None,
            connecting_uuid: None,
            client: None,
            settings,
        };

        manager.load_from_disk();

        if !manager.connections.is_empty() {
            let target = manager.settings.last_used_connection.clone();
            let uuid = if manager.connections.contains_key(&target) {
                target
            } else {
                manager
                    .connections
                    .keys()
                    .next()
                    .cloned()
                    .unwrap_or_default()
            };
            if !uuid.is_empty() {
                manager.connect_by_uuid(&uuid, cx);
            }
        }

        manager
    }

    pub fn connections(&self) -> &IndexMap<String, ConnectionInfo> {
        &self.connections
    }

    pub fn active_uuid(&self) -> Option<&str> {
        self.active_uuid.as_deref()
    }

    pub fn connecting_uuid(&self) -> Option<&str> {
        self.connecting_uuid.as_deref()
    }

    pub fn client(&self) -> Option<&Entity<ClientEntity>> {
        self.client.as_ref()
    }

    pub fn settings(&self) -> &AppSettings {
        &self.settings
    }

    pub fn settings_mut(&mut self) -> &mut AppSettings {
        &mut self.settings
    }

    fn config_dir() -> PathBuf {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("pods")
    }

    fn connections_path() -> PathBuf {
        Self::config_dir().join("connections.json")
    }

    fn load_from_disk(&mut self) {
        let path = Self::connections_path();
        if let Ok(content) = std::fs::read(&path) {
            match serde_json::from_slice::<IndexMap<String, ConnectionInfo>>(&content) {
                Ok(map) => self.connections = map,
                Err(err) => log::warn!("Failed to parse {}: {err}", path.display()),
            }
        }
    }

    pub fn save_to_disk(&self) {
        let dir = Self::config_dir();
        let path = Self::connections_path();
        let data = serde_json::to_vec_pretty(&self.connections).unwrap_or_default();
        Promise::new(async move {
            if let Err(err) = tokio::fs::create_dir_all(&dir).await {
                log::error!("Failed to create config dir: {err}");
                return;
            }
            if let Err(err) = tokio::fs::write(&path, data).await {
                log::error!("Failed to save connections: {err}");
            }
        })
        .spawn();
    }

    pub fn connect_by_uuid(&mut self, uuid: &str, cx: &mut Context<Self>) {
        let Some(info) = self.connections.get(uuid).cloned() else {
            return;
        };

        self.connecting_uuid = Some(info.uuid.clone());
        cx.notify();

        let url = info.url.clone();
        cx.spawn(async move |this, cx| {
            let result = Promise::new(async move { Engine::new(&url).await })
                .exec()
                .await;

            let _ = this.update(cx, |this, cx| {
                this.connecting_uuid = None;
                match result {
                    Ok(engine) => {
                        this.active_uuid = Some(info.uuid.clone());
                        this.settings.last_used_connection = info.uuid.clone();
                        let _ = this.settings.save();
                        let client = cx.new(|cx| ClientEntity::new(info, engine, cx));
                        this.client = Some(client);
                        cx.emit(ConnectionManagerEvent::ClientChanged);
                    }
                    Err(err) => {
                        log::error!("Failed to connect to {}: {err}", info.name);
                        cx.emit(ConnectionManagerEvent::Error(err.to_string()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn add_and_connect(
        &mut self,
        name: String,
        url: String,
        rgb: Option<(f32, f32, f32)>,
        cx: &mut Context<Self>,
    ) {
        if self.connections.values().any(|c| c.name == name) {
            cx.emit(ConnectionManagerEvent::Error(gettext_f(
                "Connection “{}” already exists",
                [name.as_str()],
            )));
            return;
        }

        let info = ConnectionInfo::new(name, url, rgb);
        let uuid = info.uuid.clone();
        self.connections.insert(uuid.clone(), info);
        self.save_to_disk();
        cx.emit(ConnectionManagerEvent::ConnectionsChanged);
        self.connect_by_uuid(&uuid, cx);
    }

    pub fn update_connection(
        &mut self,
        uuid: &str,
        name: String,
        url: String,
        cx: &mut Context<Self>,
    ) {
        if name.trim().is_empty() || url.trim().is_empty() {
            return;
        }
        if self
            .connections
            .iter()
            .any(|(key, connection)| key != uuid && connection.name == name)
        {
            cx.emit(ConnectionManagerEvent::Error(gettext_f(
                "Connection “{}” already exists",
                [name.as_str()],
            )));
            return;
        }
        let Some(connection) = self.connections.get_mut(uuid) else {
            return;
        };
        connection.name = name;
        connection.url = url;
        self.save_to_disk();
        cx.emit(ConnectionManagerEvent::ConnectionsChanged);
        if self.active_uuid.as_deref() == Some(uuid) {
            self.connect_by_uuid(uuid, cx);
        }
        cx.notify();
    }

    pub fn remove_connection(&mut self, uuid: &str, cx: &mut Context<Self>) {
        if self.connections.shift_remove(uuid).is_some() {
            if self.active_uuid.as_deref() == Some(uuid) {
                self.active_uuid = None;
                self.client = None;
                cx.emit(ConnectionManagerEvent::ClientChanged);
            }
            self.save_to_disk();
            cx.emit(ConnectionManagerEvent::ConnectionsChanged);
            cx.notify();
        }
    }
}
