mod container;
mod container_stats;
mod event;
mod image;
mod image_build_report;
mod image_history_entry;
mod image_pull_report;
mod image_push_report;
mod image_search_response_item;
mod info;
mod pod;
mod pods_prune_report;
mod port;
mod prune_report;
mod top;
mod volume;

pub use container::BindMount;
pub use container::Container;
pub use container::ContainerDetails;
pub use container::ContainerInspection;
pub use container::ContainerStatus;
pub use container::ContainerSummary;
pub use container::HealthCheckLog;
pub use container::HealthConfig;
pub use container::HealthStatus;
pub use container::MountParams;
pub use container::Mounts;
pub use container::RestartPolicy;
pub use container::VolumeMount;
pub use container_stats::AllContainerStats;
pub use container_stats::ContainerStats;
pub use container_stats::DockerContainerStats;
pub use event::Event;
pub use event::EventType;
pub use image::Image;
pub use image::ImageDetails;
pub use image::ImageInspection;
pub use image::ImageSummary;
pub use image_build_report::ImageBuildReport;
pub use image_history_entry::ImageHistoryEntry;
pub use image_pull_report::ImagePullReport;
pub use image_push_report::ImagePushReport;
pub use image_push_report::PodmanImagePushReport;
pub use image_search_response_item::ImageSearchResponseItem;
pub use info::Info;
pub use pod::Pod;
pub use pod::PodDetails;
pub use pod::PodInspection;
pub use pod::PodStatus;
pub use pod::PodSummary;
pub use pods_prune_report::PodsPruneReport;
pub use port::PortBinding;
pub use port::PortBindings;
pub use port::PortMappingProtocol;
pub use prune_report::PruneReport;
pub use top::Top;
pub use top::TopProcess;
pub use volume::Volume;
pub use volume::VolumeEntry;

pub(crate) fn parse_iso8601_unix(s: &str) -> Option<i64> {
    chrono::DateTime::parse_from_rfc3339(s)
        .or_else(|_| chrono::DateTime::parse_from_str(s, "%+"))
        .ok()
        .map(|dt| dt.timestamp())
}
