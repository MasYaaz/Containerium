use std::collections::HashSet;


pub enum Image {
    Summary(crate::dto::ImageSummary),
    Inspection(crate::dto::ImageInspection),
}

impl Image {
    pub fn id(&self) -> &str {
        match self {
            Self::Summary(dto) => &dto.id,
            Self::Inspection(dto) => &dto.summary.id,
        }
    }
}

pub struct ImageSummary {
    pub created: i64,
    pub dangling: bool,
    pub id: String,
    pub repo_tags: HashSet<String>,
    pub size: u64,
}

impl From<bollard::plugin::ImageSummary> for ImageSummary {
    fn from(value: bollard::plugin::ImageSummary) -> Self {
        Self {
            created: value.created,
            dangling: value.repo_tags.is_empty(),
            id: value.id,
            repo_tags: HashSet::from_iter(value.repo_tags),
            size: value.size as u64,
        }
    }
}

impl From<podman_api::models::LibpodImageSummary> for ImageSummary {
    fn from(value: podman_api::models::LibpodImageSummary) -> Self {
        Self {
            created: value.created.unwrap_or(0),
            dangling: value.dangling.unwrap_or(false),
            id: value.id.unwrap_or_default(),
            repo_tags: HashSet::from_iter(value.repo_tags.unwrap_or_default()),
            size: value.size.unwrap_or(0) as u64,
        }
    }
}

pub struct ImageDetails {
    pub architecture: Option<String>,
    pub author: Option<String>,
    pub cmd: Option<String>,
    pub comment: Option<String>,
    pub entrypoint: Option<String>,
    pub exposed_ports: Vec<String>,
    pub shared_size: Option<u64>,
    pub virtual_size: Option<u64>,
}

pub struct ImageInspection {
    pub summary: crate::dto::ImageSummary,
    pub details: crate::dto::ImageDetails,
}

impl From<bollard::plugin::ImageInspect> for ImageInspection {
    fn from(value: bollard::plugin::ImageInspect) -> Self {
        let (cmd, entry_point, exposed_ports) = value
            .config
            .map(|config| (config.cmd, config.entrypoint, config.exposed_ports))
            .unwrap_or_default();

        Self {
            summary: crate::dto::ImageSummary {
                created: value
                    .created
                    .and_then(|created| super::parse_iso8601_unix(&created))
                    .unwrap_or(0),
                dangling: value
                    .repo_tags
                    .as_ref()
                    .map(|repo_tags| repo_tags.is_empty())
                    .unwrap_or(true),
                id: value.id.unwrap_or_default(),
                repo_tags: HashSet::from_iter(value.repo_tags.unwrap_or_default()),
                size: value
                    .size
                    .filter(|size| *size >= 0)
                    .map(|size| size as u64)
                    .unwrap_or_default(),
            },

            details: crate::dto::ImageDetails {
                architecture: value.architecture,
                author: value.author,
                cmd: cmd.and_then(|cmd| {
                    if cmd.is_empty() {
                        None
                    } else {
                        Some(cmd.join(" "))
                    }
                }),
                comment: value.comment,
                entrypoint: entry_point.and_then(|entry_point| {
                    if entry_point.is_empty() {
                        None
                    } else {
                        Some(entry_point.join(" "))
                    }
                }),
                exposed_ports: exposed_ports.unwrap_or_default(),
                shared_size: None,
                virtual_size: None,
            },
        }
    }
}

impl From<podman_api::models::InspectImageResponseLibpod> for ImageInspection {
    fn from(value: podman_api::models::InspectImageResponseLibpod) -> Self {
        let (cmd, entry_point, exposed_ports) = value
            .config
            .map(|config| (config.cmd, config.entrypoint, config.exposed_ports))
            .unwrap_or_default();

        Self {
            summary: ImageSummary {
                created: value
                    .created
                    .map(|date_time| date_time.timestamp())
                    .unwrap_or(0),
                dangling: value
                    .repo_tags
                    .as_ref()
                    .map(|repo_tags| repo_tags.is_empty())
                    .unwrap_or(true),
                id: value.id.unwrap_or_default(),
                repo_tags: HashSet::from_iter(value.repo_tags.unwrap_or_default()),
                size: value
                    .size
                    .filter(|size| *size >= 0)
                    .map(|size| size as u64)
                    .unwrap_or_default(),
            },
            details: ImageDetails {
                architecture: value.architecture,
                author: value.author,
                cmd: cmd.and_then(|cmd| {
                    if cmd.is_empty() {
                        None
                    } else {
                        Some(cmd.join(" "))
                    }
                }),
                comment: value.comment,
                entrypoint: entry_point.and_then(|entry_point| {
                    if entry_point.is_empty() {
                        None
                    } else {
                        Some(entry_point.join(" "))
                    }
                }),
                exposed_ports: exposed_ports
                    .map(|exposed_ports| exposed_ports.into_keys().collect())
                    .unwrap_or_default(),
                shared_size: None,
                virtual_size: value
                    .virtual_size
                    .filter(|virtual_size| *virtual_size >= 0)
                    .map(|virtual_| virtual_ as u64),
            },
        }
    }
}
