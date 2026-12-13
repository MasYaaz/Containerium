use containerium_engine::dto;

#[derive(Default)]
pub struct VolumesStore {
    items: Vec<dto::Volume>,
}

impl VolumesStore {
    pub(super) fn items(&self) -> &[dto::Volume] {
        &self.items
    }

    pub(super) fn replace(&mut self, items: Vec<dto::Volume>) {
        self.items = items;
    }
}
