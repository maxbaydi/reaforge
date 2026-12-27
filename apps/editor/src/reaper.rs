//! Настройки вида самого REAPER: что тема попросит в нём включить. Выбирают их по
//! правой кнопке на макете и в общем списке.

use catalog::{Panel, View};
use dioxus::prelude::*;
use project::Project;

use crate::editor::editor;
use crate::fields::Choice;
use crate::names;
use crate::quick::clip_image;
use crate::text::t;

/// Значения, от которых зависит макет: имена из справочника.
pub const HIDDEN: &str = "hidden";
pub const INSIDE: &str = "inside";
pub const OVER: &str = "over";
pub const DOTTED: &str = "dotted";
pub const TIME: &str = "time";
pub const NONE: &str = "none";
pub const BARS_MINIMAL: &str = "bars-minimal";
pub const TOP: &str = "top";
pub const BOTTOM: &str = "bottom";
pub const ABOVE_RULER: &str = "above-ruler";
pub const RECTIFIED: &str = "rectified";

/// Списки полосы микшера, которые REAPER не покажет: их место занимают остальные.
pub fn hidden_lists(project: &Project) -> Vec<&'static str> {
    let lists = [
        (View::MixerEffects, "fxlist"),
        (View::MixerSends, "sendlist"),
    ];
    let hidden = lists
        .into_iter()
        .filter(|(view, _)| project.view(*view).id == HIDDEN);
    hidden.map(|(_, list)| list).collect()
}

const CLIP: [View; 4] = [
    View::ClipName,
    View::ClipButtons,
    View::Peaks,
    View::GridOrder,
];
const GRID: [View; 4] = [
    View::GridOrder,
    View::GridLines,
    View::GridStyle,
    View::GridDensity,
];
const RULER: [View; 2] = [View::RulerUnit, View::RulerSecond];
/// С этого начинаются ключи цветов линейки времени.
const RULER_KEYS: &str = "col_tl_";
const MIXER: [View; 3] = [View::MixerMaster, View::MixerEffects, View::MixerSends];
const GRID_KEYS: [&str; 3] = ["col_gridlines", "col_gridlines2", "col_gridlines3"];

/// Настройки REAPER для куска окна с этим цветом.
pub fn of_key(key: &str) -> &'static [View] {
    if clip_image(Some(key)).is_some() {
        &CLIP
    } else if GRID_KEYS.contains(&key) {
        &GRID
    } else if key.starts_with(RULER_KEYS) {
        &RULER
    } else {
        &[]
    }
}

/// Настройки REAPER для элемента этой панели.
pub fn of_panel(panel: Panel) -> &'static [View] {
    match panel {
        Panel::Mixer | Panel::MasterMixer => &MIXER,
        Panel::Track | Panel::MasterTrack => &[View::TracksSide],
        Panel::Transport => &[View::TransportPlace],
        Panel::Envelope => &[],
    }
}

/// Одна настройка: её значения и «Не менять».
#[component]
fn ViewField(view: View) -> Element {
    let editor = editor();
    let chosen = editor.document.read().project().reaper.get(&view).cloned();
    let choose = move |choice: Option<&'static str>| {
        editor.change(|project| match choice {
            Some(id) => {
                project.reaper.insert(view, id.to_owned());
            }
            None => {
                project.reaper.remove(&view);
            }
        });
    };
    let title = names::view(view);
    rsx! {
        div { class: "view-field", role: "group", "aria-label": title,
            span { {title} }
            div { class: "choices",
                Choice {
                    name: t("Не менять", "Leave as is"),
                    chosen: chosen.is_none(),
                    onclick: move |_| choose(None),
                }
                for choice in view.choices() {
                    Choice {
                        key: "{choice.id}",
                        name: names::view_choice(view, choice.id),
                        chosen: chosen.as_deref() == Some(choice.id),
                        onclick: move |_| choose(Some(choice.id)),
                    }
                }
            }
        }
    }
}

/// Часть меню по правой кнопке: настройки REAPER для того, на чём нажали.
#[component]
pub fn ViewItems(views: &'static [View]) -> Element {
    if views.is_empty() {
        return rsx! {};
    }
    rsx! {
        hr {}
        p { class: "caption", {t("В самом REAPER", "In REAPER itself")} }
        for view in views.iter().copied() {
            ViewField { key: "{view:?}", view }
        }
    }
}

/// Все настройки REAPER сразу.
#[component]
pub fn ViewList() -> Element {
    rsx! {
        section { class: "views",
            h2 { {t("В самом REAPER", "In REAPER itself")} }
            p { class: "hint",
                {t(
                    "Этого тема задать не может: это настройки REAPER. «Применить в REAPER» включит их вместе с темой, а «Вернуть» — вернёт прежние. Макет показывает выбранное; без выбора — то, что в REAPER после установки.",
                    "A theme cannot set these: they are REAPER settings. “Apply in REAPER” turns them on with the theme, and “Restore” brings the previous ones back. The canvas shows what is chosen; with no choice, what REAPER has after installation.",
                )}
            }
            for view in View::ALL {
                ViewField { key: "{view:?}", view }
            }
        }
    }
}
