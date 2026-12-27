//! «Цвет трека» у фона панели: сколько его подмешано к обычному треку и к
//! выделенному и насколько панель под ним затемнена.

use dioxus::prelude::*;
use editing::{TINTED, Tint};

use crate::editor::editor;
use crate::fields::SliderField;
use crate::paint::{WHOLE, percent, share};
use crate::text::t;

#[component]
pub fn TrackTint() -> Element {
    let mut editor = editor();
    let panel = editor.panel();
    if !TINTED.contains(&panel) {
        return rsx! {};
    }
    let tint = editing::tint(&editor.design());
    let mut set = move |tint: Tint| {
        editor.continue_theme(&format!("tint {panel:?}"), |project| {
            editing::set_tint(project, panel, tint);
        });
        // Без цвета у треков правки не было бы видно.
        editor.stage.write().show_colors();
    };
    let plain = move |value: f32| {
        // Пока выделенный трек не отличается, он меняется вместе с остальными.
        let is_same = tint.selected == tint.plain;
        let plain = share(value);
        set(Tint {
            plain,
            selected: if is_same { plain } else { tint.selected },
            ..tint
        });
    };
    let selected = move |value: f32| {
        set(Tint {
            selected: share(value),
            ..tint
        });
    };
    let shade = move |value: f32| {
        set(Tint {
            shade: share(value),
            ..tint
        });
    };
    rsx! {
        SliderField {
            name: t("Цвет трека", "Track color"),
            unit: "%",
            value: percent(tint.plain),
            min: 0.0,
            max: WHOLE,
            onchange: plain,
        }
        SliderField {
            name: t("У выделенного", "When selected"),
            unit: "%",
            value: percent(tint.selected),
            min: 0.0,
            max: WHOLE,
            onchange: selected,
        }
        SliderField {
            name: t("Затемнение под цветом", "Darken under the color"),
            unit: "%",
            value: percent(tint.shade),
            min: 0.0,
            max: WHOLE,
            onchange: shade,
        }
    }
}
