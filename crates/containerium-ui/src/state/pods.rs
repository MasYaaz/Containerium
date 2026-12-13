use containerium_engine::dto;

#[derive(Default)]
pub struct PodsStore {
    items: Vec<dto::PodSummary>,
}

impl PodsStore {
    pub(super) fn items(&self) -> &[dto::PodSummary] {
        &self.items
    }

    pub(super) fn replace(&mut self, items: Vec<dto::PodSummary>) {
        self.items = items;
    }
}
