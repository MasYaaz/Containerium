use std::path::PathBuf;

use serde::Deserialize;
use serde::Serialize;

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortDirection {
    #[default]
    Asc,
    Desc,
}

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ContainersViewMode {
    #[default]
    Grid,
    List,
}

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ContainersSortAttribute {
    #[default]
    Name,
    Image,
}

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PodsSortAttribute {
    #[default]
    Name,
    Containers,
}

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ImagesSortAttribute {
    #[default]
    Name,
    Tag,
    Containers,
}

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VolumesSortAttribute {
    #[default]
    Name,
    Age,
    Containers,
}

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppThemeMode {
    Light,
    Dark,
    #[default]
    System,
}

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppWindowFrameMode {
    System,
    #[default]
    Containerium,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ContainersPanelSettings {
    pub view: ContainersViewMode,
    pub sort_direction: SortDirection,
    pub sort_attribute: ContainersSortAttribute,
    pub show_running_first: bool,
}

impl Default for ContainersPanelSettings {
    fn default() -> Self {
        Self {
            view: ContainersViewMode::Grid,
            sort_direction: SortDirection::Asc,
            sort_attribute: ContainersSortAttribute::Name,
            show_running_first: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PodsPanelSettings {
    pub sort_direction: SortDirection,
    pub sort_attribute: PodsSortAttribute,
    pub show_running_first: bool,
}

impl Default for PodsPanelSettings {
    fn default() -> Self {
        Self {
            sort_direction: SortDirection::Asc,
            sort_attribute: PodsSortAttribute::Name,
            show_running_first: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ImagesPanelSettings {
    pub sort_direction: SortDirection,
    pub sort_attribute: ImagesSortAttribute,
}

impl Default for ImagesPanelSettings {
    fn default() -> Self {
        Self {
            sort_direction: SortDirection::Asc,
            sort_attribute: ImagesSortAttribute::Name,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct VolumesPanelSettings {
    pub sort_direction: SortDirection,
    pub sort_attribute: VolumesSortAttribute,
}

impl Default for VolumesPanelSettings {
    fn default() -> Self {
        Self {
            sort_direction: SortDirection::Asc,
            sort_attribute: VolumesSortAttribute::Name,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PanelSettings {
    pub containers: ContainersPanelSettings,
    pub pods: PodsPanelSettings,
    pub images: ImagesPanelSettings,
    pub volumes: VolumesPanelSettings,
}

impl Default for PanelSettings {
    fn default() -> Self {
        Self {
            containers: ContainersPanelSettings::default(),
            pods: PodsPanelSettings::default(),
            images: ImagesPanelSettings::default(),
            volumes: VolumesPanelSettings::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub theme_mode: AppThemeMode,
    pub window_frame_mode: AppWindowFrameMode,
    pub rounded_window_corners: bool,
    pub is_maximized: bool,
    pub last_used_connection: String,
    pub last_used_view: String,
    pub last_used_container_file_path: String,
    pub show_log_timestamps: bool,
    pub resource_refresh_interval_secs: u64,
    pub image_search_registries: Vec<String>,
    pub text_view_font_scale: f64,
    pub terminal_font_scale: f64,
    pub panels: PanelSettings,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme_mode: AppThemeMode::System,
            window_frame_mode: AppWindowFrameMode::Containerium,
            rounded_window_corners: true,
            is_maximized: false,
            last_used_connection: String::new(),
            last_used_view: String::new(),
            last_used_container_file_path: String::new(),
            show_log_timestamps: false,
            resource_refresh_interval_secs: 5,
            image_search_registries: vec![
                "docker.io".to_owned(),
                "quay.io".to_owned(),
                "registry.fedoraproject.org".to_owned(),
            ],
            text_view_font_scale: 1.0,
            terminal_font_scale: 1.0,
            panels: PanelSettings::default(),
        }
    }
}

impl AppSettings {
    pub fn config_path() -> PathBuf {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("pods").join("settings.json")
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        match std::fs::read_to_string(&path) {
            Ok(content) => serde_json::from_str(&content).unwrap_or_else(|err| {
                log::warn!("Failed to parse settings at {}: {err}", path.display());
                Self::default()
            }),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) -> anyhow::Result<()> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(path, json)?;
        Ok(())
    }
}
