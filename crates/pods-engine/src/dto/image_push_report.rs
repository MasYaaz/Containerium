#[derive(serde::Deserialize)]
pub struct ImagePushReport {
    pub stream: Option<String>,
    pub error: Option<String>,
}

impl From<bollard::plugin::PushImageInfo> for ImagePushReport {
    fn from(value: bollard::plugin::PushImageInfo) -> Self {
        Self {
            stream: value.status,
            error: value.error_detail.map(|detail| {
                detail
                    .message
                    .unwrap_or_else(|| detail.code.map(|code| code.to_string()).unwrap_or_default())
            }),
        }
    }
}

pub struct PodmanImagePushReport(pub String);

impl TryFrom<PodmanImagePushReport> for ImagePushReport {
    type Error = anyhow::Error;

    fn try_from(value: PodmanImagePushReport) -> Result<Self, Self::Error> {
        serde_json::from_str(&value.0).map_err(anyhow::Error::from)
    }
}
