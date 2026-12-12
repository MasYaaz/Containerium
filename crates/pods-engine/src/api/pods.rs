
#[allow(clippy::large_enum_variant)]
pub enum Pods {
    Docker,
    Podman(podman_api::api::Pods),
}

impl Pods {
    pub fn get(&self, id: impl Into<String>) -> crate::api::Pod {
        match self {
            Self::Docker => crate::api::Pod::Docker,
            Self::Podman(pods) => crate::api::Pod::Podman(pods.get(id.into())),
        }
    }
}

impl Pods {
    pub async fn create(&self, opts: crate::opts::PodCreateOpts) -> anyhow::Result<String> {
        match self {
            Self::Docker => anyhow::bail!("pods are not supported by the Docker API"),
            Self::Podman(pods) => pods
                .create(&opts.into())
                .await
                .map_err(anyhow::Error::from)
                .map(|pod| pod.id().to_string()),
        }
    }

    pub async fn list(&self) -> anyhow::Result<Vec<crate::dto::PodSummary>> {
        match self {
            Self::Docker => anyhow::bail!("pods are not supported by the Docker API"),
            Self::Podman(pods) => pods
                .list(&podman_api::opts::PodListOpts::builder().build())
                .await
                .map_err(anyhow::Error::from)
                .map(|summaries| summaries.into_iter().map(Into::into).collect()),
        }
    }

    pub async fn prune(&self) -> anyhow::Result<crate::dto::PodsPruneReport> {
        match self {
            Self::Docker => anyhow::bail!("pods are not supported by the Docker API"),
            Self::Podman(pods) => pods
                .prune()
                .await
                .map_err(anyhow::Error::from)
                .map(Into::into),
        }
    }
}
