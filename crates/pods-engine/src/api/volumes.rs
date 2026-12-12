
pub enum Volumes {
    Docker(bollard::Docker),
    Podman(podman_api::api::Volumes),
}

impl Volumes {
    pub fn get(&self, name: impl Into<String>) -> crate::api::Volume {
        match self {
            Self::Docker(docker) => crate::api::Volume::Docker {
                docker: docker.clone(),
                name: name.into(),
            },
            Self::Podman(volumes) => crate::api::Volume::Podman(volumes.get(name.into())),
        }
    }
}

impl Volumes {
    pub async fn create(
        &self,
        opts: crate::opts::VolumeCreateOpts,
    ) -> anyhow::Result<String> {
        match self {
            Self::Docker(docker) => docker
                .create_volume(opts)
                .await
                .map_err(anyhow::Error::from)
                .map(|volume| volume.name),
            Self::Podman(volumes) => volumes
                .create(&opts.into())
                .await
                .map_err(anyhow::Error::from)
                .map(|volume| volume.name.unwrap()),
        }
    }

    pub async fn list(&self) -> anyhow::Result<Vec<crate::dto::Volume>> {
        match self {
            Self::Docker(docker) => docker
                .list_volumes(Option::<bollard::query_parameters::ListVolumesOptions>::None)
                .await
                .map_err(anyhow::Error::from)
                .map(|response| {
                    response
                        .volumes
                        .unwrap_or_default()
                        .into_iter()
                        .map(Into::into)
                        .collect()
                }),
            Self::Podman(volumes) => volumes
                .list(&Default::default())
                .await
                .map_err(anyhow::Error::from)
                .map(|volumes| volumes.into_iter().map(Into::into).collect()),
        }
    }

    pub async fn prune(
        &self,
        opts: crate::opts::VolumesPruneOpts,
    ) -> anyhow::Result<crate::dto::PruneReport> {
        match self {
            Self::Docker(docker) => docker
                .prune_volumes(Some(opts))
                .await
                .map_err(anyhow::Error::from)
                .map(Into::into),
            Self::Podman(volumes) => volumes
                .prune(&opts.into())
                .await
                .map_err(anyhow::Error::from)
                .map(Into::into),
        }
    }
}
