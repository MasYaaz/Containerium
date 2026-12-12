use std::collections::HashMap;

#[derive(Clone, Default)]
pub struct ImageBuildOpts {
    pub dockerfile: String,
    pub labels: HashMap<String, String>,
    pub path: String,
    pub tag: String,
}

impl From<ImageBuildOpts> for bollard::query_parameters::BuildImageOptions {
    fn from(value: ImageBuildOpts) -> Self {
        Self {
            dockerfile: value.dockerfile,
            t: Some(value.tag),
            labels: Some(value.labels),
            ..Default::default()
        }
    }
}

impl From<ImageBuildOpts> for podman_api::opts::ImageBuildOpts {
    fn from(value: ImageBuildOpts) -> Self {
        Self::builder(value.path)
            .dockerfile(value.dockerfile)
            .labels(value.labels)
            .tag(value.tag)
            .build()
    }
}
