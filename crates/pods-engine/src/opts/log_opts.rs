use smart_default::SmartDefault;

#[derive(SmartDefault)]
pub struct LogsOpts {
    pub follow: bool,
    pub since: i64,
    pub stderr: bool,
    pub stdout: bool,
    #[default("all".to_string())]
    pub tail: String,
    pub timestamps: bool,
    pub until: i64,
}

impl From<LogsOpts> for bollard::query_parameters::LogsOptions {
    fn from(value: LogsOpts) -> Self {
        Self {
            follow: value.follow,
            stdout: value.stdout,
            stderr: value.stderr,
            since: value.since as i32,
            until: value.until as i32,
            timestamps: value.timestamps,
            tail: value.tail,
        }
    }
}

impl From<LogsOpts> for podman_api::opts::ContainerLogsOpts {
    fn from(value: LogsOpts) -> podman_api::opts::ContainerLogsOpts {
        podman_api::opts::ContainerLogsOpts::builder()
            .follow(value.follow)
            .since(value.since.to_string())
            .stderr(value.stderr)
            .stdout(value.stdout)
            .tail(value.tail)
            .timestamps(value.timestamps)
            .until(value.until.to_string())
            .build()
    }
}
