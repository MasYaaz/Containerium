pub mod api;
pub mod archive;
pub mod auth;
pub mod conn;
pub mod dto;
pub mod opts;

use futures::StreamExt;
use futures::TryStreamExt;
use futures::stream::BoxStream;

#[derive(Clone, Debug, serde::Serialize)]
#[serde(untagged)]
pub enum Response<D, P> {
    Docker(D),
    Podman(P),
}

#[derive(Clone, Debug)]
pub struct Capabilities {
    pub kube_generation: bool,
    pub manual_health_check: bool,
    /// list of image formats if there exist more than a standard format
    pub image_formats: Option<Vec<&'static str>>,
    pub pods: bool,
    pub prune_external_images: bool,
    pub push_image_tls_verify: bool,
    pub prune_all_volumes: bool,
    pub prune_volumes_until: bool,
}

#[derive(Clone, Debug)]
pub enum Engine {
    Docker(bollard::Docker),
    Podman(podman_api::Podman),
}

impl Engine {
    pub async fn new<U: AsRef<str>>(uri: U) -> anyhow::Result<Self> {
        let docker = bollard::Docker::connect_with_host(uri.as_ref())?;

        match docker
            .version()
            .await?
            .components
            .unwrap_or_default()
            .iter()
            .map(|c| c.name.as_str())
            .find(|n| matches!(*n, "Podman Engine" | "Engine"))
        {
            Some("Podman Engine") => Ok(Self::Podman(podman_api::Podman::new(uri)?)),
            Some(_) => Ok(Self::Docker(docker)),
            None => Err(anyhow::anyhow!("no suitable engine detected")),
        }
    }

    pub fn capabilities(&self) -> Capabilities {
        match self {
            Self::Docker(_) => Capabilities {
                kube_generation: false,
                manual_health_check: false,
                image_formats: None,
                pods: false,
                prune_external_images: false,
                push_image_tls_verify: false,
                prune_all_volumes: true,
                prune_volumes_until: false,
            },
            Self::Podman(_) => Capabilities {
                kube_generation: true,
                manual_health_check: true,
                image_formats: Some(vec!["oci", "docker"]),
                pods: true,
                prune_external_images: true,
                push_image_tls_verify: true,
                prune_all_volumes: false,
                prune_volumes_until: true,
            },
        }
    }
}

impl Engine {
    pub fn containers(&self) -> crate::api::Containers {
        match self {
            Self::Docker(docker) => crate::api::Containers::Docker(docker.to_owned()),
            Self::Podman(podman) => crate::api::Containers::Podman(podman.containers()),
        }
    }

    pub fn images(&self) -> crate::api::Images {
        match self {
            Self::Docker(docker) => crate::api::Images::Docker(docker.to_owned()),
            Self::Podman(podman) => crate::api::Images::Podman(podman.images()),
        }
    }

    pub fn pods(&self) -> crate::api::Pods {
        match self {
            Self::Docker(_) => crate::api::Pods::Docker,
            Self::Podman(podman) => crate::api::Pods::Podman(podman.pods()),
        }
    }

    pub fn volumes(&self) -> crate::api::Volumes {
        match self {
            Self::Docker(docker) => crate::api::Volumes::Docker(docker.to_owned()),
            Self::Podman(podman) => crate::api::Volumes::Podman(podman.volumes()),
        }
    }
}

impl Engine {
    pub async fn info(&self) -> anyhow::Result<crate::dto::Info> {
        match self {
            Self::Docker(docker) => docker
                .info()
                .await
                .map_err(anyhow::Error::from)
                .map(Into::into),
            Self::Podman(podman) => podman
                .info()
                .await
                .map_err(anyhow::Error::from)
                .map(Into::into),
        }
    }

    pub async fn json(&self) -> anyhow::Result<String> {
        match self {
            Self::Docker(docker) => {
                docker
                    .info()
                    .await
                    .map_err(anyhow::Error::from)
                    .and_then(|response| {
                        serde_json::to_string_pretty(&response).map_err(anyhow::Error::from)
                    })
            }
            Self::Podman(podman) => {
                podman
                    .info()
                    .await
                    .map_err(anyhow::Error::from)
                    .and_then(|response| {
                        serde_json::to_string_pretty(&response).map_err(anyhow::Error::from)
                    })
            }
        }
    }

    pub async fn ping(&self) -> anyhow::Result<()> {
        match self {
            Self::Docker(docker) => docker.ping().await.map_err(anyhow::Error::from).map(|_| ()),
            Self::Podman(podman) => podman.ping().await.map_err(anyhow::Error::from).map(|_| ()),
        }
    }

    pub fn events(&self) -> BoxStream<'_, anyhow::Result<crate::dto::Event>> {
        match self {
            Self::Docker(docker) => docker
                .events(None)
                .map_err(anyhow::Error::from)
                .map_ok(crate::dto::Event::Docker)
                .boxed(),
            Self::Podman(podman) => podman
                .events(&Default::default())
                .map_err(anyhow::Error::from)
                .map_ok(crate::dto::Event::Podman)
                .boxed(),
        }
    }
}
