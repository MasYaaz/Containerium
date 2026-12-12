use std::fmt;

use serde::Deserialize;
use serde::Serialize;

use crate::i18n::gettext;

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConnectionInfo {
    pub uuid: String,
    pub name: String,
    pub url: String,
    pub rgb: Option<(f32, f32, f32)>,
}

impl ConnectionInfo {
    pub fn new(name: String, url: String, rgb: Option<(f32, f32, f32)>) -> Self {
        Self {
            uuid: uuid::Uuid::new_v4().to_string(),
            name,
            url,
            rgb,
        }
    }

    pub fn is_local(&self) -> bool {
        self.url.starts_with("unix://")
    }

    pub fn is_remote(&self) -> bool {
        !self.is_local()
    }
}

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq)]
pub enum ActionState {
    Cancelled,
    Failed,
    Finished,
    #[default]
    Ongoing,
}

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq)]
pub enum EngineType {
    Docker,
    #[default]
    Podman,
}

impl From<&pods_engine::Engine> for EngineType {
    fn from(value: &pods_engine::Engine) -> Self {
        match *value {
            pods_engine::Engine::Docker(_) => Self::Docker,
            pods_engine::Engine::Podman(_) => Self::Podman,
        }
    }
}

impl fmt::Display for EngineType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&match self {
            Self::Docker => gettext("Docker"),
            Self::Podman => gettext("Podman"),
        })
    }
}

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq)]
pub enum ContainerHealthStatus {
    Healthy,
    Starting,
    #[default]
    Unconfigured,
    Unhealthy,
}

impl From<pods_engine::dto::HealthStatus> for ContainerHealthStatus {
    fn from(value: pods_engine::dto::HealthStatus) -> Self {
        match value {
            pods_engine::dto::HealthStatus::Healthy => Self::Healthy,
            pods_engine::dto::HealthStatus::Starting => Self::Starting,
            pods_engine::dto::HealthStatus::Unconfigured => Self::Unconfigured,
            pods_engine::dto::HealthStatus::Unhealthy => Self::Unhealthy,
        }
    }
}

impl fmt::Display for ContainerHealthStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&match self {
            Self::Healthy => gettext("Healthy"),
            Self::Starting => gettext("Checking"),
            Self::Unconfigured => gettext("Unconfigured"),
            Self::Unhealthy => gettext("Unhealthy"),
        })
    }
}

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq)]
pub enum ContainerRestartPolicy {
    Always,
    #[default]
    No,
    OnFailure,
    UnlessStopped,
}

impl From<pods_engine::dto::RestartPolicy> for ContainerRestartPolicy {
    fn from(value: pods_engine::dto::RestartPolicy) -> Self {
        match value {
            pods_engine::dto::RestartPolicy::Always => Self::Always,
            pods_engine::dto::RestartPolicy::No => Self::No,
            pods_engine::dto::RestartPolicy::OnFailure => Self::OnFailure,
            pods_engine::dto::RestartPolicy::UnlessStopped => Self::UnlessStopped,
        }
    }
}

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq)]
pub enum ContainerStatus {
    Configured,
    Created,
    Dead,
    Exited,
    Initialized,
    Paused,
    Removing,
    Restarting,
    Running,
    Starting,
    Stopped,
    Stopping,
    #[default]
    Unknown,
}

impl ContainerStatus {
    pub fn is_transition(self) -> bool {
        matches!(
            self,
            Self::Removing | Self::Restarting | Self::Starting | Self::Stopping
        )
    }

    pub fn can_start(self) -> bool {
        matches!(
            self,
            Self::Configured | Self::Created | Self::Exited | Self::Initialized | Self::Stopped
        )
    }

    pub fn can_stop(self) -> bool {
        matches!(self, Self::Running | Self::Restarting)
    }

    pub fn can_kill(self) -> bool {
        matches!(
            self,
            Self::Running | Self::Stopping | Self::Restarting | Self::Paused
        )
    }

    pub fn can_restart(self) -> bool {
        !matches!(self, Self::Paused | Self::Removing | Self::Unknown)
    }

    pub fn can_pause(self) -> bool {
        self == Self::Running
    }

    pub fn can_resume(self) -> bool {
        self == Self::Paused
    }

    pub fn can_force_delete(self) -> bool {
        self != Self::Removing
    }
}

impl Ord for ContainerStatus {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match self {
            Self::Running => match other {
                Self::Running => std::cmp::Ordering::Equal,
                _ => std::cmp::Ordering::Greater,
            },
            Self::Paused => match other {
                Self::Running => std::cmp::Ordering::Less,
                Self::Paused => std::cmp::Ordering::Equal,
                _ => std::cmp::Ordering::Greater,
            },
            _ => match other {
                Self::Running | Self::Paused => std::cmp::Ordering::Less,
                _ => std::cmp::Ordering::Equal,
            },
        }
    }
}

impl PartialOrd for ContainerStatus {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl From<pods_engine::dto::ContainerStatus> for ContainerStatus {
    fn from(value: pods_engine::dto::ContainerStatus) -> Self {
        match value {
            pods_engine::dto::ContainerStatus::Configured => Self::Configured,
            pods_engine::dto::ContainerStatus::Created => Self::Created,
            pods_engine::dto::ContainerStatus::Dead => Self::Dead,
            pods_engine::dto::ContainerStatus::Exited => Self::Exited,
            pods_engine::dto::ContainerStatus::Initialized => Self::Initialized,
            pods_engine::dto::ContainerStatus::Paused => Self::Paused,
            pods_engine::dto::ContainerStatus::Removing => Self::Removing,
            pods_engine::dto::ContainerStatus::Restarting => Self::Restarting,
            pods_engine::dto::ContainerStatus::Running => Self::Running,
            pods_engine::dto::ContainerStatus::Stopped => Self::Stopped,
            pods_engine::dto::ContainerStatus::Stopping => Self::Stopping,
            pods_engine::dto::ContainerStatus::Unknown => Self::Unknown,
        }
    }
}

impl fmt::Display for ContainerStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&match self {
            Self::Configured => gettext("Configured"),
            Self::Created => gettext("Created"),
            Self::Dead => gettext("Dead"),
            Self::Exited => gettext("Exited"),
            Self::Initialized => gettext("Initialized"),
            Self::Paused => gettext("Paused"),
            Self::Removing => gettext("Removing"),
            Self::Restarting => gettext("Restarting"),
            Self::Running => gettext("Running"),
            Self::Starting => gettext("Starting"),
            Self::Stopped => gettext("Stopped"),
            Self::Stopping => gettext("Stopping"),
            Self::Unknown => gettext("Unknown"),
        })
    }
}

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq)]
pub enum PodStatus {
    Created,
    Dead,
    Degraded,
    Error,
    Exited,
    Paused,
    Restarting,
    Running,
    Starting,
    Stopped,
    Stopping,
    #[default]
    Unknown,
}

impl PodStatus {
    pub fn is_transition(self) -> bool {
        matches!(self, Self::Restarting | Self::Starting | Self::Stopping)
    }

    pub fn can_start(self) -> bool {
        matches!(self, Self::Created | Self::Exited | Self::Stopped)
    }

    pub fn can_stop(self) -> bool {
        matches!(self, Self::Degraded | Self::Running)
    }

    pub fn can_kill(self) -> bool {
        !self.can_start()
    }

    pub fn can_restart(self) -> bool {
        matches!(self, Self::Running)
    }

    pub fn can_pause(self) -> bool {
        matches!(self, Self::Running)
    }

    pub fn can_resume(self) -> bool {
        matches!(self, Self::Paused)
    }

    pub fn can_delete(self) -> bool {
        !matches!(self, Self::Running | Self::Paused)
    }
}

impl Ord for PodStatus {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match self {
            Self::Running => match other {
                Self::Running => std::cmp::Ordering::Equal,
                _ => std::cmp::Ordering::Greater,
            },
            Self::Paused => match other {
                Self::Running => std::cmp::Ordering::Less,
                Self::Paused => std::cmp::Ordering::Equal,
                _ => std::cmp::Ordering::Greater,
            },
            _ => match other {
                Self::Running | Self::Paused => std::cmp::Ordering::Less,
                _ => std::cmp::Ordering::Equal,
            },
        }
    }
}

impl PartialOrd for PodStatus {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl From<pods_engine::dto::PodStatus> for PodStatus {
    fn from(value: pods_engine::dto::PodStatus) -> Self {
        match value {
            pods_engine::dto::PodStatus::Created => Self::Created,
            pods_engine::dto::PodStatus::Dead => Self::Dead,
            pods_engine::dto::PodStatus::Degraded => Self::Degraded,
            pods_engine::dto::PodStatus::Error => Self::Error,
            pods_engine::dto::PodStatus::Exited => Self::Exited,
            pods_engine::dto::PodStatus::Paused => Self::Paused,
            pods_engine::dto::PodStatus::Restarting => Self::Restarting,
            pods_engine::dto::PodStatus::Running => Self::Running,
            pods_engine::dto::PodStatus::Stopped => Self::Stopped,
            pods_engine::dto::PodStatus::Unknown => Self::Unknown,
        }
    }
}

impl fmt::Display for PodStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&match self {
            Self::Created => gettext("Created"),
            Self::Dead => gettext("Dead"),
            Self::Degraded => gettext("Degraded"),
            Self::Error => gettext("Error"),
            Self::Exited => gettext("Exited"),
            Self::Paused => gettext("Paused"),
            Self::Restarting => gettext("Restarting"),
            Self::Running => gettext("Running"),
            Self::Starting => gettext("Starting"),
            Self::Stopped => gettext("Stopped"),
            Self::Stopping => gettext("Stopping"),
            Self::Unknown => gettext("Unknown"),
        })
    }
}
