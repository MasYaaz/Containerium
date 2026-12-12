
pub enum Pod {
    Summary(crate::dto::PodSummary),
    Inspection(crate::dto::PodInspection),
}

impl Pod {
    pub fn id(&self) -> &str {
        match self {
            Self::Summary(summary) => &summary.id,
            Self::Inspection(inspection) => &inspection.summary.id,
        }
    }
}

#[derive(Debug, Clone)]
pub struct PodSummary {
    pub created: i64,
    pub id: String,
    pub name: String,
    pub status: PodStatus,
}

impl From<podman_api::models::ListPodsReport> for PodSummary {
    fn from(value: podman_api::models::ListPodsReport) -> Self {
        Self {
            created: value
                .created
                .map(|created| created.timestamp_millis())
                .unwrap_or(0),
            id: value.id.unwrap_or_default(),
            name: value.name.unwrap_or_default(),
            status: PodmanPodStatus(value.status).into(),
        }
    }
}

pub struct PodDetails {
    pub hostname: String,
}

pub struct PodInspection {
    pub summary: crate::dto::PodSummary,
    pub details: crate::dto::PodDetails,
}

impl From<podman_api::models::InspectPodData> for PodInspection {
    fn from(value: podman_api::models::InspectPodData) -> Self {
        Self {
            summary: crate::dto::PodSummary {
                created: value
                    .created
                    .map(|created| created.timestamp_millis())
                    .unwrap_or(0),
                id: value.id.unwrap_or_default(),
                name: value.name.unwrap_or_default(),
                status: PodmanPodStatus(value.state).into(),
            },
            details: crate::dto::PodDetails {
                hostname: value.hostname.unwrap_or_default(),
            },
        }
    }
}

#[derive(Debug, Default, Copy, Clone)]
pub enum PodStatus {
    Created,
    Dead,
    Degraded,
    Error,
    Exited,
    Paused,
    Restarting,
    Running,
    Stopped,
    #[default]
    Unknown,
}

struct PodmanPodStatus(Option<String>);
impl From<PodmanPodStatus> for PodStatus {
    fn from(value: PodmanPodStatus) -> Self {
        value
            .0
            .as_deref()
            .map(|status| match status {
                "Created" => Self::Created,
                "Dead" => Self::Dead,
                "Degraded" => Self::Degraded,
                "Error" => Self::Error,
                "Exited" => Self::Exited,
                "Paused" => Self::Paused,
                "Restarting" => Self::Restarting,
                "Stopped" => Self::Stopped,
                "Running" => Self::Running,
                _ => Default::default(),
            })
            .unwrap_or_default()
    }
}
