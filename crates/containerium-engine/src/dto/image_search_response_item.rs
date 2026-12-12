pub struct ImageSearchResponseItem {
    pub automated: Option<String>,
    pub description: Option<String>,
    pub index: Option<String>,
    pub is_official: bool,
    pub name: Option<String>,
    pub stars: u64,
}

impl From<bollard::plugin::ImageSearchResponseItem> for ImageSearchResponseItem {
    fn from(value: bollard::plugin::ImageSearchResponseItem) -> Self {
        Self {
            automated: None,
            description: value.description,
            index: None,
            is_official: value.is_official.unwrap_or(false),
            name: value.name,
            stars: value.star_count.unwrap_or(0) as u64,
        }
    }
}

impl From<podman_api::models::RegistrySearchResponse> for ImageSearchResponseItem {
    fn from(value: podman_api::models::RegistrySearchResponse) -> Self {
        Self {
            automated: value.automated,
            description: value.description,
            index: value.index,
            is_official: value
                .official
                .map(|official| !official.is_empty())
                .unwrap_or(false),
            name: value.name,
            stars: value.stars.unwrap_or(0) as u64,
        }
    }
}
