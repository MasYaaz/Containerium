use gpui_component::description_list::DescriptionList;

pub fn property_table() -> DescriptionList {
    DescriptionList::new().columns(1).bordered(true)
}
