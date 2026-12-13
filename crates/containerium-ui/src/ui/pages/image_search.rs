use super::*;

pub fn render_image_search_panel(
    client: Entity<ClientEntity>,
    registries: &[String],
    search_input: &Entity<InputState>,
    cx: &App,
) -> impl IntoElement {
    let results: Vec<(String, String, String, u64, bool)> = client
        .read(cx)
        .image_search_results()
        .iter()
        .filter_map(|item| {
            item.name.clone().map(|name| {
                (
                    name,
                    item.index.clone().unwrap_or_default(),
                    item.description.clone().unwrap_or_default(),
                    item.stars,
                    item.is_official,
                )
            })
        })
        .collect();
    let muted = cx.theme().muted_foreground;
    let border = cx.theme().border;
    let secondary = cx.theme().secondary;
    let query = search_input.read(cx).value().trim().to_owned();
    let registries = registries.to_vec();
    let search_client = client.clone();
    page_shell()
        .child(
            h_flex()
                .w_full()
                .min_w_0()
                .flex_wrap()
                .justify_between()
                .items_start()
                .gap(px(10.0))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap(px(3.0))
                        .child(page_title(gettext("Search Images")))
                        .child(div().text_xs().text_color(muted).child(gettext(
                            "Search Docker Hub and the registries configured in Settings",
                        ))),
                )
                .child(
                    h_flex()
                        .flex_1()
                        .min_w_0()
                        .justify_end()
                        .gap(px(8.0))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .max_w(px(300.0))
                                .child(Input::new(search_input).small()),
                        )
                        .child(
                            Button::new("search-registry-images")
                                .primary()
                                .small()
                                .icon(IconName::Search)
                                .label(gettext("Search"))
                                .on_click(move |_, _, cx| {
                                    if !query.is_empty() {
                                        search_client.update(cx, |client, cx| {
                                            client.search_images(
                                                query.clone(),
                                                registries.clone(),
                                                cx,
                                            )
                                        });
                                    }
                                }),
                        ),
                ),
        )
        .child(if results.is_empty() {
            empty_state(
                gettext("Search for an image to see registry results"),
                muted,
            )
            .into_any_element()
        } else {
            let client_for_list = client.clone();
            div()
                .id("image-search-results-scroll")
                .flex_1()
                .min_h_0()
                .min_w_0()
                .overflow_y_scrollbar()
                .child(
                    v_flex()
                        .w_full()
                        .gap(px(8.0))
                        .children(results.iter().enumerate().map(
                            move |(ix, (name, registry, description, stars, official))| {
                                let name = name.clone();
                                let registry = registry.clone();
                                let description = description.clone();
                                let title = if *official {
                                    format!("{name} · {}", gettext("Official"))
                                } else {
                                    name.clone()
                                };
                                let pull_name = if registry.is_empty()
                                    || name.starts_with(&format!("{registry}/"))
                                {
                                    name.clone()
                                } else {
                                    format!("{registry}/{name}")
                                };
                                let reference_label = if registry.is_empty() {
                                    name.clone()
                                } else {
                                    pull_name.clone()
                                };
                                let client = client_for_list.clone();
                                h_flex()
                                    .w_full()
                                    .h(px(74.0))
                                    .px(px(14.0))
                                    .gap(px(12.0))
                                    .rounded(px(8.0))
                                    .border_1()
                                    .border_color(border)
                                    .bg(secondary)
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        v_flex()
                                            .flex_1()
                                            .min_w_0()
                                            .gap(px(3.0))
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_semibold()
                                                    .child(SharedString::from(title)),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(muted)
                                                    .child(SharedString::from(reference_label)),
                                            )
                                            .child(div().text_xs().text_color(muted).child(
                                                SharedString::from(format!(
                                                    "{description} · {stars} {}",
                                                    gettext("stars")
                                                )),
                                            )),
                                    )
                                    .child(
                                        Button::new(("pull-search-result", ix))
                                            .primary()
                                            .xsmall()
                                            .icon(IconName::ArrowDown)
                                            .tooltip(format!("{} {pull_name}", gettext("Pull")))
                                            .accessibility_label(gettext("Pull image"))
                                            .on_click(move |_, _, cx| {
                                                client.update(cx, |client, cx| {
                                                    client.pull_image(
                                                        opts::ImagePullOpts {
                                                            reference: pull_name.clone(),
                                                        },
                                                        cx,
                                                    )
                                                })
                                            }),
                                    )
                            },
                        )),
                )
                .into_any_element()
        })
}
