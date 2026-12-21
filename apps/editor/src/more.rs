//! «Дополнительно»: всё, без чего обычно обходятся.

use dioxus::prelude::*;

use crate::editor::editor;
use crate::icon::{ADD, Icon, LESS};
use crate::settings;
use crate::text::t;

/// Прячет редкие настройки. Открытое остаётся открытым во всех вкладках и после
/// перезапуска: кому нужны подробности, тому они нужны всегда.
#[component]
pub fn More(children: Element) -> Element {
    let mut advanced = editor().advanced;
    let is_open = advanced();
    let toggle = move |_| {
        advanced.set(!is_open);
        settings::change(|settings| settings.advanced = !is_open);
    };
    rsx! {
        button { class: "more", "aria-expanded": "{is_open}", onclick: toggle,
            Icon { drawing: if is_open { LESS } else { ADD } }
            {t("Дополнительно", "More settings")}
        }
        if is_open {
            {children}
        }
    }
}
