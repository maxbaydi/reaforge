//! «Цифры на шкале»: показывать ли на индикаторе числа.

use catalog::Property;
use dioxus::prelude::*;

use crate::editor::editor;
use crate::fields::CheckField;
use crate::inspector::kind;
use crate::text::t;

/// Галочка видна, когда выбран один индикатор.
#[component]
pub fn MeterScale() -> Element {
    let editor = editor();
    let (panel, design) = (editor.panel(), editor.design());
    let selection = editor.selection.read();
    let [id] = selection.as_slice() else {
        return rsx! {};
    };
    if !kind(&design, panel, id).accepts(Property::ScaleUnlitTop) {
        return rsx! {};
    }
    let Some(shown) = editing::scale_shown(&design) else {
        return rsx! {};
    };
    let pieces = editor.pieces.read();
    let own = pieces.iter().find(|piece| piece.id == *id);
    let is_narrow = shown && own.is_some_and(|piece| piece.scale.is_none());
    // Цифры обычно убирают со всех индикаторов сразу.
    let document = editor.document.read();
    let others = document.project().panels.values();
    let differs = others
        .filter_map(editing::scale_shown)
        .any(|other| other != shown);
    rsx! {
        CheckField {
            name: t("Цифры на шкале", "Scale numbers"),
            value: shown,
            onchange: move |shown| {
                editor.change_design(|design| editing::set_scale(design, shown));
            },
        }
        if differs {
            button {
                class: "add",
                onclick: move |_| {
                    editor
                        .change(|project| {
                            for design in project.panels.values_mut() {
                                editing::set_scale(design, shown);
                            }
                        });
                },
                {t("Так у всех индикаторов", "Same for all meters")}
            }
        }
        if is_narrow {
            p { class: "hint",
                {t(
                    "Индикатор узкий: цифры появятся, если сделать его шире или увеличить масштаб экрана.",
                    "The meter is narrow: the numbers appear when it is wider or the display scale is larger.",
                )}
            }
        }
    }
}
