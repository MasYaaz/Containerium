use containerium_engine::dto;

#[derive(Default)]
pub struct ImagesStore {
    items: Vec<dto::ImageSummary>,
}

impl ImagesStore {
    pub(super) fn items(&self) -> &[dto::ImageSummary] {
        &self.items
    }

    pub(super) fn replace(&mut self, items: Vec<dto::ImageSummary>) {
        self.items = items;
    }
}
