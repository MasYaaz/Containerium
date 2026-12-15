#[derive(Debug)]
pub struct Volume {
    pub name: String,
    pub created_at: i64,
    pub driver: String,
    pub mountpoint: String,
}

impl From<bollard::plugin::Volume> for Volume {
    fn from(value: bollard::plugin::Volume) -> Self {
        Self {
            name: value.name,
            created_at: value
                .created_at
                .and_then(|created_at| super::parse_iso8601_unix(&created_at))
                .unwrap_or(0),
            driver: value.driver,
            mountpoint: value.mountpoint,
        }
    }
}

impl From<podman_api::models::Volume> for Volume {
    fn from(value: podman_api::models::Volume) -> Self {
        Self {
            name: value.name,
            created_at: value
                .created_at
                .and_then(|created_at| super::parse_iso8601_unix(&created_at))
                .unwrap_or(0),
            driver: value.driver,
            mountpoint: value.mountpoint,
        }
    }
}

#[derive(Clone, Debug)]
pub struct VolumeEntry {
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
}
