//! Окно редактора целиком.

use dioxus::prelude::*;
use project::Role;

use crate::buttons::Buttons;
use crate::canvas::{Canvas, Shield, follow};
use crate::colors::{ColorList, ColorsPage};
use crate::editor::{Notice, Tab, use_editor};
use crate::files::{self, Questions, use_files};
use crate::inspector::Inspector;
use crate::keys::use_keys;
use crate::look::Look;
use crate::messages;
use crate::show::Show;
use crate::side::Side;
use crate::stage::Page;
use crate::text::t;
use crate::theme::Theme;
use crate::top::Top;

#[component]
pub fn App() -> Element {
    // Ошибка открытия видна в верхней строке, а работа начинается с шаблона.
    let mut failure = None;
    let mut editor = use_editor(|| {
        let (document, error) = files::first();
        failure = error;
        document
    });
    use_hook(|| {
        if let Some(error) = failure {
            let notice = Notice::Failure(messages::load(&error));
            editor.notice.set(Some(notice));
        }
    });
    use_files(editor);
    use_keys(editor);

    let problems = use_memo(move || {
        let document = editor.document.read();
        let faults = editor.board.read().as_ref().err().cloned();
        let faults = faults.unwrap_or_default();
        let mut problems: Vec<String> = faults
            .iter()
            .map(|problem| messages::problem(document.project(), problem))
            .collect();
        // Неизвестный рисунок уже назван проверкой проекта.
        if problems.is_empty() {
            problems.extend(editor.gallery.read().as_ref().err().map(messages::art));
        }
        problems
    });
    let mut tab = editor.tab;
    let page = use_memo(move || editor.stage.read().page);
    let tabs = [
        (Tab::Properties, t("Свойства", "Properties")),
        (Tab::Look, t("Вид", "Look")),
        (Tab::Theme, t("Тема", "Theme")),
        (Tab::Show, t("Показ", "View")),
    ];

    rsx! {
        div {
            class: "window",
            // Образцы картинок лежат на том же цвете, что и в REAPER.
            style: "--theme-panel:{editor.palette.read().color(Role::Panel)}",
            onpointermove: |event| follow(&event),
            onpointerup: move |_| editor.release(),
            onpointercancel: move |_| editor.cancel(),
            if let Ok(gallery) = editor.gallery.read().as_ref() {
                style { {gallery.style().to_owned()} }
            }
            Top { ready: problems.read().is_empty() }
            Side {}
            main { class: "stage", "data-testid": "stage",
                if problems.read().is_empty() {
                    match page() {
                        Page::Panel => rsx! {
                            Canvas {}
                        },
                        Page::Buttons => rsx! {
                            Buttons {}
                        },
                        Page::Colors => rsx! {
                            ColorsPage {}
                        },
                    }
                } else {
                    div { class: "failure",
                        h1 { {t("Тему пока не собрать", "The theme cannot be built yet")} }
                        ul { role: "alert",
                            for (index , problem) in problems.read().iter().enumerate() {
                                li { key: "{index}", "{problem}" }
                            }
                        }
                    }
                }
            }
            aside { class: "inspector",
                div { class: "tabs", role: "tablist",
                    for (known , name) in tabs {
                        button {
                            key: "{name}",
                            role: "tab",
                            "aria-selected": "{tab() == known}",
                            onclick: move |_| tab.set(known),
                            {name}
                        }
                    }
                }
                div { class: "sections",
                    match tab() {
                        Tab::Properties => match page() {
                            Page::Panel => rsx! {
                                Inspector {}
                            },
                            Page::Buttons => rsx! {
                                p { class: "hint",
                                    {t(
                                        "Место этих кнопок задаёт REAPER. Их знаки и цвета — во вкладке «Вид».",
                                        "REAPER places these buttons. Their signs and colors are on the “Look” tab.",
                                    )}
                                }
                            },
                            Page::Colors => rsx! {
                                ColorList {}
                            },
                        },
                        Tab::Look => rsx! {
                            Look {}
                        },
                        Tab::Theme => rsx! {
                            Theme {}
                        },
                        Tab::Show => rsx! {
                            Show {}
                        },
                    }
                }
            }
            Shield {}
            Questions {}
        }
    }
}
