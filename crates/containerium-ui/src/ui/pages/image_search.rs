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
    let searching = client.read(cx).image_searching();
    let registries = registries.to_vec();
    let search_client = client.clone();
    page_shell()
        .pr(px(0.0))
        .child(
            div().w_full().pr(px(20.0)).flex().justify_center().child(
                v_flex()
                    .w_full()
                    .max_w(px(960.0))
                    .gap(px(3.0))
                    .child(page_title(gettext("Search Images")))
                    .child(div().text_xs().text_color(muted).child(gettext(
                        "Search Docker Hub and the registries configured in Settings",
                    ))),
            ),
        )
        .child(
            div()
                .id("image-search-page-scroll")
                .flex_1()
                .min_h_0()
                .min_w_0()
                .w_full()
                .overflow_y_scrollbar()
                .child(
                    div().w_full().pr(px(20.0)).flex().justify_center().child(
                        v_flex()
                            .w_full()
                            .max_w(px(960.0))
                            .min_w_0()
                            .pb(px(16.0))
                            .gap(px(12.0))
                            .child(
                                h_flex()
                                    .w_full()
                                    .min_w_0()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .child(Input::new(search_input).small()),
                                    )
                                    .child(
                                        Button::new("search-registry-images")
                                            .primary()
                                            .small()
                                            .icon(IconName::Search)
                                            .label(if searching {
                                                gettext("Searching…")
                                            } else {
                                                gettext("Search")
                                            })
                                            .disabled(searching || query.is_empty())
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
                            )
                            .child(if searching {
                                v_flex()
                                    .w_full()
                                    .min_h(px(180.0))
                                    .items_center()
                                    .justify_center()
                                    .gap(px(10.0))
                                    .child(Spinner::new())
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(muted)
                                            .child(gettext("Searching image registries…")),
                                    )
                                    .into_any_element()
                            } else if results.is_empty() {
                                empty_state(
                                    gettext("Search for an image to see registry results"),
                                    muted,
                                )
                                .min_h(px(180.0))
                                .into_any_element()
                            } else {
                                let client_for_list = client.clone();
                                v_flex()
                                    .w_full()
                                    .gap(px(8.0))
                                    .children(results.iter().enumerate().map(
                                        move |(
                                            ix,
                                            (name, registry, description, stars, official),
                                        )| {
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
                                            v_flex()
                                                .w_full()
                                                .min_w_0()
                                                .p(px(14.0))
                                                .gap(px(8.0))
                                                .rounded(px(10.0))
                                                .border_1()
                                                .border_color(border)
                                                .bg(secondary)
                                                .child(
                                                    h_flex()
                                                        .w_full()
                                                        .min_w_0()
                                                        .items_start()
                                                        .gap(px(12.0))
                                                        .child(
                                                            v_flex()
                                                                .flex_1()
                                                                .min_w_0()
                                                                .gap(px(4.0))
                                                                .child(
                                                                    h_flex()
                                                                        .min_w_0()
                                                                        .flex_wrap()
                                                                        .items_center()
                                                                        .gap(px(8.0))
                                                                        .child(
                                                                            div()
                                                                                .min_w_0()
                                                                                .text_sm()
                                                                                .font_semibold()
                                                                                .child(SharedString::from(title)),
                                                                        )
                                                                        .when(*official, |row| {
                                                                            row.child(
                                                                                Tag::info()
                                                                                    .small()
                                                                                    .child(gettext("Official")),
                                                                            )
                                                                        }),
                                                                )
                                                                .child(
                                                                    div()
                                                                        .text_xs()
                                                                        .text_color(muted)
                                                                        .whitespace_normal()
                                                                        .child(SharedString::from(reference_label)),
                                                                ),
                                                        )
                                                        .child(
                                                            Button::new(("pull-search-result", ix))
                                                                .primary()
                                                                .small()
                                                                .icon(IconName::ArrowDown)
                                                                .tooltip(format!("{} {pull_name}", gettext("Pull")))
                                                                .accessibility_label(format!("{} {pull_name}", gettext("Pull image")))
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
                                                        ),
                                                )
                                                .when(!description.is_empty(), |card| {
                                                    card.child(
                                                        div()
                                                            .text_xs()
                                                            .text_color(muted)
                                                            .whitespace_normal()
                                                            .child(SharedString::from(description)),
                                                    )
                                                })
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(muted)
                                                        .child(SharedString::from(format!(
                                                            "{stars} {}",
                                                            gettext("stars")
                                                        ))),
                                                )
                                        },
                                    ))
                                    .into_any_element()
                            }),
                    ),
                ),
        )
}
