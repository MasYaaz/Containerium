use super::*;

pub fn render_activity_log_panel(client: Entity<ClientEntity>, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    let border_color = theme.border;
    let muted_fg = theme.muted_foreground;
    let secondary_bg = theme.secondary;
    let actions = client.read(cx).actions().to_vec();

    page_shell()
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .child(page_title(gettext("Background Actions")))
                .child({
                    let c = client.clone();
                    Button::new("clear-finished-actions")
                        .outline()
                        .small()
                        .icon(gpui_kit_assets::IconName::Trash)
                        .label(gettext("Clear Finished"))
                        .on_click(move |_, _, cx| {
                            c.update(cx, |cl, cx| cl.clear_finished_actions(cx));
                        })
                }),
        )
        .child(if actions.is_empty() {
            empty_state(gettext("No recent actions"), muted_fg).into_any_element()
        } else {
            v_flex()
                .gap(px(8.0))
                .children(actions.into_iter().map(|act| {
                    let state_tag = match act.state {
                        ActionState::Ongoing => Tag::info().small().child(gettext("Ongoing")),
                        ActionState::Finished => Tag::success().small().child(gettext("Finished")),
                        ActionState::Failed => Tag::danger().small().child(gettext("Failed")),
                        ActionState::Cancelled => {
                            Tag::warning().small().child(gettext("Cancelled"))
                        }
                    };
                    let output = act.output.clone();
                    let clipboard_output = output.join("\n");

                    v_flex()
                        .p(px(12.0))
                        .rounded(px(8.0))
                        .border_1()
                        .border_color(border_color)
                        .bg(secondary_bg)
                        .gap(px(4.0))
                        .child(
                            h_flex()
                                .justify_between()
                                .items_center()
                                .child(
                                    h_flex()
                                        .gap(px(8.0))
                                        .items_center()
                                        .when(act.state == ActionState::Ongoing, |row| {
                                            row.child(Spinner::new())
                                        })
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_semibold()
                                                .child(SharedString::from(act.description)),
                                        ),
                                )
                                .child(
                                    h_flex()
                                        .items_center()
                                        .gap(px(6.0))
                                        .when(!clipboard_output.is_empty(), |row| {
                                            let clipboard_output = clipboard_output.clone();
                                            row.child(
                                                Button::new(("copy-action-output", act.id))
                                                    .ghost()
                                                    .xsmall()
                                                    .label(gettext("Copy Output"))
                                                    .on_click(move |_, _, cx| {
                                                        cx.write_to_clipboard(
                                                            ClipboardItem::new_string(
                                                                clipboard_output.clone(),
                                                            ),
                                                        );
                                                    }),
                                            )
                                        })
                                        .child(state_tag),
                                ),
                        )
                        .when(!output.is_empty(), |box_el| {
                            box_el.child(
                                div()
                                    .id(("action-output-scroll", act.id))
                                    .max_h(px(240.0))
                                    .overflow_y_scroll()
                                    .rounded(px(5.0))
                                    .bg(cx.theme().background)
                                    .p(px(8.0))
                                    .child(v_flex().gap(px(2.0)).children(output.into_iter().map(
                                        |line| {
                                            div()
                                                .text_xs()
                                                .font_family("monospace")
                                                .text_color(muted_fg)
                                                .child(SharedString::from(line))
                                        },
                                    ))),
                            )
                        })
                }))
                .into_any_element()
        })
}
