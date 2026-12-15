pub enum Exec {
    Docker { docker: bollard::Docker, id: String },
    Podman(podman_api::api::Exec),
}

impl Exec {
    pub fn id(&self) -> &str {
        match self {
            Self::Docker { id, .. } => id,
            Self::Podman(exec) => exec.id().as_ref(),
        }
    }
}

impl Exec {
    pub async fn resize(&self, width: usize, height: usize) -> anyhow::Result<()> {
        match self {
            Self::Docker { docker, id } => docker
                .resize_exec(
                    id,
                    bollard::query_parameters::ResizeExecOptions {
                        w: width as i32,
                        h: height as i32,
                    },
                )
                .await
                .map_err(anyhow::Error::from),
            Self::Podman(exec) => exec
                .resize(width, height)
                .await
                .map_err(anyhow::Error::from),
        }
    }

    pub async fn start(&self, tty: bool) -> anyhow::Result<crate::conn::ExecStart> {
        match self {
            Self::Docker { docker, id } => docker
                .start_exec(
                    id,
                    Some(bollard::exec::StartExecOptions {
                        tty,
                        ..Default::default()
                    }),
                )
                .await
                .map_err(anyhow::Error::from)
                .map(Into::into),
            Self::Podman(exec) => exec
                .start(&podman_api::opts::ExecStartOpts::builder().tty(tty).build())
                .await
                .map_err(anyhow::Error::from)
                .map(Into::into),
        }
    }

    pub async fn exit_code(&self) -> anyhow::Result<Option<i64>> {
        match self {
            Self::Docker { docker, id } => docker
                .inspect_exec(id)
                .await
                .map_err(anyhow::Error::from)
                .map(|response| response.exit_code),
            Self::Podman(exec) => exec
                .inspect()
                .await
                .map_err(anyhow::Error::from)
                .map(|response| response.get("ExitCode").and_then(|code| code.as_i64())),
        }
    }
}
