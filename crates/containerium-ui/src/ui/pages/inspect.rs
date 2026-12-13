use containerium_core::i18n::gettext;
use containerium_core::rt::Promise;
use containerium_engine::Engine;
use gpui::AppContext;
use gpui::Context;
use gpui::Entity;
use gpui::IntoElement;
use gpui::ParentElement;
use gpui::Render;
use gpui::SharedString;
use gpui::Styled;
use gpui::Window;
use gpui::div;
use gpui::prelude::*;
use gpui::px;
use gpui_component::ActiveTheme;
use gpui_component::h_flex;
use gpui_component::input::Editor;
use gpui_component::input::EditorState;
use gpui_component::spinner::Spinner;
use gpui_component::v_flex;

#[derive(Debug, Clone)]
pub enum InspectTarget {
    Container(String),
    Pod(String),
    Image(String),
    Volume(String),
}

pub struct InspectViewerEntity {
    editor: Entity<EditorState>,
    loading: bool,
    error: Option<String>,
}

impl InspectViewerEntity {
    pub fn new(
        engine: Engine,
        target: InspectTarget,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let editor = cx.new(|cx| EditorState::new(window, cx));
        let mut entity = Self {
            editor,
            loading: true,
            error: None,
        };
        entity.load(engine, target, window, cx);
        entity
    }

    fn load(
        &mut self,
        engine: Engine,
        target: InspectTarget,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.loading = true;
        self.error = None;
        let editor = self.editor.clone();

        window
            .spawn(cx, async move |cx| {
                let res = Promise::new(async move {
                    let raw = match target {
                        InspectTarget::Container(id) => engine.containers().get(id).json().await?,
                        InspectTarget::Pod(id) => engine.pods().get(id).json().await?,
                        InspectTarget::Image(id) => engine.images().get(id).json().await?,
                        InspectTarget::Volume(name) => engine.volumes().get(name).json().await?,
                    };
                    let formatted = match serde_json::from_str::<serde_json::Value>(&raw) {
                        Ok(val) => serde_json::to_string_pretty(&val).unwrap_or(raw),
                        Err(_) => raw,
                    };
                    anyhow::Ok(formatted)
                })
                .exec()
                .await;

                let _ = cx.update(|window, cx| {
                    if let Ok(text) = res {
                        editor.update(cx, |ed, cx| {
                            ed.set_value(text, window, cx);
                        });
                    }
                });
            })
            .detach();

        // Mark loading complete once initial spawn is scheduled; editor updates reactively
        self.loading = false;
    }
}

impl Render for InspectViewerEntity {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .flex_1()
            .size_full()
            .gap(px(8.0))
            .when(self.loading, |el| {
                el.child(
                    h_flex()
                        .gap(px(8.0))
                        .child(Spinner::new())
                        .child(gettext("Loading JSON...")),
                )
            })
            .when_some(self.error.as_ref(), |el, err| {
                el.child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().danger)
                        .child(SharedString::from(err.clone())),
                )
            })
            .child(
                div()
                    .flex_1()
                    .size_full()
                    // The detail page's scroll viewport does not give this editor a
                    // bounded height, so `h_full()` collapses to the editor's
                    // one-line default. Give the JSON viewer a useful viewport.
                    .min_h(px(520.0))
                    .h(px(520.0))
                    .child(Editor::new(&self.editor).readonly(true).h_full()),
            )
    }
}
