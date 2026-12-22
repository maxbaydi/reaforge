//! Подсказка о выбранном элементе, которого сейчас не видно на панели.

use catalog::Property;
use dioxus::prelude::*;

use crate::editor::editor;
use crate::names;
use crate::text::t;

/// Почему выбранного элемента сейчас не видно и как его показать. Иначе правки
/// делались бы вслепую.
#[component]
pub fn Unseen(id: String) -> Element {
    let editor = editor();
    let design = editor.design();
    let is_seen = editor.pieces.read().iter().any(|piece| piece.id == id);
    let Some(element) = design.elements.iter().find(|known| known.id == id) else {
        return rsx! {};
    };
    if is_seen {
        return rsx! {};
    }
    let view = editor.view.read();
    let document = editor.document.read();
    // Правило, которое прячет элемент, само говорит, чего ему не хватает.
    let rule = editing::origin(&element.style, &view, Property::Visible);
    let reason = rule.map(|rule| {
        let conditions = element.style.rules[rule].when.iter();
        let texts: Vec<String> = conditions
            .map(|condition| names::condition(document.project(), condition))
            .collect();
        texts.join(", ")
    });
    let is_whole = editor.stage.read().whole;
    rsx! {
        p { class: "hint warning", role: "status",
            {t("Сейчас этого элемента на панели не видно", "This element is not on the panel right now")}
            if let Some(reason) = reason.filter(|reason| !reason.is_empty()) {
                ": {reason}"
            }
            ". "
            {t(
                "Ширину панели и её состояние меняет вкладка «Показ».",
                "The View tab changes the width and the state of the panel.",
            )}
        }
        if is_whole {
            button { class: "add", onclick: move |_| editor.show_alone(),
                {t("Открыть панель отдельно", "Open the panel alone")}
            }
        }
    }
}
