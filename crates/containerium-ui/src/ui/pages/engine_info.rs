use super::super::components::property_table;
use super::*;

pub fn render_info_panel(client: Entity<ClientEntity>, cx: &App) -> impl IntoElement {
    let client_ref = client.read(cx);
    let mut list = property_table();

    list = list
        .item(
            gettext("Connection"),
            client_ref.connection().name.clone(),
            1,
        )
        .item(gettext("Engine"), client_ref.engine_type().to_string(), 1)
        .item(gettext("URL"), client_ref.connection().url.clone(), 1);

    if let Some(info) = client_ref.info() {
        if let Some(v) = &info.version {
            list = list.item(gettext("Version"), v.clone(), 1);
        }
        if let Some(h) = &info.hostname {
            list = list.item(gettext("Hostname"), h.clone(), 1);
        }
        if let Some(os) = &info.os {
            list = list.item(gettext("OS"), os.clone(), 1);
        }
        if let Some(arch) = &info.arch {
            list = list.item(gettext("Architecture"), arch.clone(), 1);
        }
        if let Some(cpus) = info.cpus {
            list = list.item(gettext("CPUs"), cpus.to_string(), 1);
        }
        if let Some(mem) = info.mem_total {
            list = list.item(gettext("Memory"), format_bytes(mem), 1);
        }
        if let Some(sd) = &info.storage_driver {
            list = list.item(gettext("Storage Driver"), sd.clone(), 1);
        }
    }

    scrollable_page(
        page_title(gettext("Engine Information")).into_any_element(),
        list.into_any_element(),
    )
}
