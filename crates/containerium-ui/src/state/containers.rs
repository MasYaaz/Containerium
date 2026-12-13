use containerium_engine::dto;

#[derive(Default)]
pub struct ContainersStore {
    items: Vec<dto::Container>,
}

impl ContainersStore {
    pub(super) fn items(&self) -> &[dto::Container] {
        &self.items
    }

    pub(super) fn replace(&mut self, items: Vec<dto::Container>) {
        self.items = items;
    }
}
