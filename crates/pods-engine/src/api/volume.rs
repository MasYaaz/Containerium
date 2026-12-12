
#[derive(Debug)]
pub enum Volume {
    Docker {
        docker: bollard::Docker,
        name: String,
    },
    Podman(podman_api::api::Volume),
}

impl Volume {
    pub async fn inspect(&self) -> anyhow::Result<crate::dto::Volume> {
        match self {
            Self::Docker { docker, name: id } => docker
                .inspect_volume(id)
                .await
                .map_err(anyhow::Error::from)
                .map(Into::into),
            Self::Podman(volume) => volume
                .inspect()
                .await
                .map_err(anyhow::Error::from)
                .map(Into::into),
        }
    }

    pub async fn json(&self) -> anyhow::Result<String> {
        match self {
            Self::Docker { docker, name: id } => docker
                .inspect_volume(id)
                .await
                .map_err(anyhow::Error::from)
                .and_then(|response| {
                    serde_json::to_string_pretty(&response).map_err(anyhow::Error::from)
                }),
            Self::Podman(volume) => volume
                .inspect()
                .await
                .map_err(anyhow::Error::from)
                .and_then(|response| {
                    serde_json::to_string_pretty(&response).map_err(anyhow::Error::from)
                }),
        }
    }

    pub async fn remove(&self, force: bool) -> anyhow::Result<()> {
        match self {
            Self::Docker { docker, name } => docker
                .remove_volume(
                    name,
                    Some(bollard::query_parameters::RemoveVolumeOptions { force }),
                )
                .await
                .map_err(anyhow::Error::from),
            Self::Podman(volume) => if force {
                volume.remove().await
            } else {
                volume.delete().await
            }
            .map_err(anyhow::Error::from),
        }
    }
}
