//! С чего начинается новая тема.

use dioxus::prelude::*;

use crate::document::Document;
use crate::editor::editor;
use crate::files::{focus, pick, switch};
use crate::starter;
use crate::text::t;

/// Выбор в окне «Новая тема».
#[component]
pub fn Sources() -> Element {
    let editor = editor();
    let mut question = editor.question;
    let mut start = move |document: Document| {
        question.set(None);
        switch(editor, document);
    };
    rsx! {
        div { class: "sources",
            Source {
                name: t("Из шаблона", "From the template"),
                about: t(
                    "Простая тема, где все панели уже расставлены",
                    "A simple theme with every panel already laid out",
                ),
                is_main: true,
                onclick: move |()| start(Document::new(starter::starter(), None)),
            }
            Source {
                name: t("Атриум", "Atrium"),
                about: t(
                    "Законченная тёмная тема: можно брать и менять под себя",
                    "A finished dark theme to take and make your own",
                ),
                onclick: move |()| start(Document::new(starter::showcase(), None)),
            }
            Source {
                name: t("Из открытой темы", "From the open theme"),
                about: t(
                    "Копия с другим именем, сама тема не изменится",
                    "A copy with another name; the theme itself stays as is",
                ),
                onclick: move |()| {
                    let base = editor.document.peek().project().clone();
                    start(Document::based_on(base));
                },
            }
            Source {
                name: t("Из файла…", "From a file…"),
                about: t("Копия темы с диска", "A copy of a theme on disk"),
                onclick: move |()| async move {
                    question.set(None);
                    if let Some(document) = pick(editor).await {
                        let base = document.project().clone();
                        switch(editor, Document::based_on(base));
                    }
                },
            }
        }
        div { class: "answers",
            button { onclick: move |_| question.set(None), {t("Отмена", "Cancel")} }
        }
    }
}

#[component]
fn Source(
    name: &'static str,
    about: &'static str,
    #[props(default)] is_main: bool,
    onclick: EventHandler<()>,
) -> Element {
    rsx! {
        button {
            class: "source",
            "aria-label": name,
            "aria-description": about,
            onmounted: move |event| async move {
                if is_main {
                    focus(event).await;
                }
            },
            onclick: move |_| onclick.call(()),
            b { {name} }
            span { {about} }
        }
    }
}
