//! Как показана панель: размер, макет, состояние, масштаб.

use catalog::Flag;
use dioxus::prelude::*;
use project::{Parameter, Scale};

use crate::editor::editor;
use crate::fields::{CheckField, Choice, SliderField};
use crate::icon::{self, IconButton};
use crate::input::{Input, Kind};
use crate::more::More;
use crate::names;
use crate::picker::ColorField;
use crate::stage::{Page, ZOOMS, used_flags, used_parameters};
use crate::text::t;

#[component]
pub fn Show() -> Element {
    let mut stage = editor().stage;
    let current = stage.read();
    rsx! {
        if current.page == Page::Panel {
            PanelState {}
        }
        section {
            h2 { {t("Увеличение", "Zoom")} }
            div { class: "choices",
                for zoom in ZOOMS {
                    Choice {
                        key: "{zoom}",
                        name: "×{zoom}",
                        chosen: current.zoom() == zoom,
                        onclick: move |_| stage.write().set_zoom(zoom),
                    }
                }
            }
        }
        section {
            h2 { {t("Эталон", "Reference")} }
            CheckField {
                name: t("Эталон над холстом", "Reference above the canvas"),
                value: editor().has_reference(),
                onchange: move |shown| match shown {
                    true => editor().show_reference(),
                    false => editor().hide_reference(),
                },
            }
            p { class: "hint",
                {t(
                    "Снимок программы, на которую должна быть похожа тема. Вставьте его (Ctrl+V) или выберите файл; цвета с него берёт пипетка.",
                    "A screenshot of the program your theme should look like. Paste it (Ctrl+V) or choose a file; the eyedropper picks colors from it.",
                )}
            }
        }
        More {
            if current.page == Page::Panel {
                Layouts {}
                Parameters {}
            }
            section {
                h2 { {t("Масштаб экрана", "Display scale")} }
                div { class: "choices",
                    for scale in Scale::ALL {
                        Choice {
                            key: "{scale.percent()}",
                            name: "{scale.percent()} %",
                            chosen: current.scale == scale,
                            onclick: move |_| stage.write().scale = scale,
                        }
                    }
                }
            }
        }
    }
}

/// Размер, макет и состояние показанной панели.
#[component]
fn PanelState() -> Element {
    let editor = editor();
    let mut stage = editor.stage;
    let panel = use_memo(move || stage.read().panel);
    let flags = use_memo(move || used_flags(editor.document.read().project(), panel()));
    let current = stage.read();
    let (state, limits) = (current.settings(), current.limits());
    let size = (state.width, state.height);

    rsx! {
        section {
            h2 { {t("Размер панели", "Panel size")} }
            if let Some((min, max)) = limits.width.filter(|_| !current.is_fluid()) {
                SliderField {
                    name: t("Ширина", "Width"),
                    value: state.width,
                    min,
                    max,
                    onchange: move |width| stage.write().resize(width, size.1),
                }
            }
            SliderField {
                name: t("Высота", "Height"),
                value: state.height,
                min: limits.height.0,
                max: limits.height.1,
                onchange: move |height| stage.write().resize(size.0, height),
            }
        }
        section {
            h2 { {t("Состояние", "State")} }
            div { class: "choices",
                Choice {
                    name: t("Кнопки включены", "Buttons on"),
                    chosen: state.lit,
                    onclick: move |_| {
                        let mut stage = stage.write();
                        let state = stage.state_mut();
                        state.lit = !state.lit;
                    },
                }
                for flag in flags() {
                    Choice {
                        key: "{flag:?}",
                        name: names::flag(flag),
                        chosen: state.flags.contains(&flag),
                        onclick: move |_| stage.write().toggle(flag),
                    }
                }
            }
            if state.flags.contains(&Flag::Colored) {
                ColorField {
                    name: t("Цвет трека", "Track color"),
                    value: current.track_color(),
                    onchange: move |color| stage.write().set_track_color(color),
                }
            }
        }
    }
}

/// Параметры темы, от которых зависит вид этой панели.
#[component]
fn Parameters() -> Element {
    let editor = editor();
    let used = use_memo(move || {
        let panel = editor.stage.read().panel;
        used_parameters(editor.document.read().project(), panel)
    });
    if used.read().is_empty() {
        return rsx! {};
    }
    rsx! {
        section {
            h2 { {t("Параметры темы", "Theme parameters")} }
            for parameter in used() {
                ParameterInput { key: "{parameter.id}", parameter }
            }
        }
    }
}

/// Макеты панели: выбор, новое имя, добавление и удаление.
#[component]
fn Layouts() -> Element {
    let editor = editor();
    let mut stage = editor.stage;
    let mut typed = use_signal(String::new);
    let design = editor.design();
    let chosen = stage.read().layout.clone();
    let can_use = editing::is_free_name(&design, &typed.read());
    let add = move || {
        let name = typed.peek().trim().to_owned();
        if editing::is_free_name(&editor.current(), &name) {
            editor.change_design(|design| editing::add_layout(design, &name));
            stage.write().layout = Some(name);
            typed.set(String::new());
        }
    };
    let rename = {
        let old = chosen.clone();
        move |()| {
            let name = typed.peek().trim().to_owned();
            if let Some(old) = &old {
                // Сначала имя показанного макета: старого уже не будет.
                stage.write().layout = Some(name.clone());
                editor.change_design(|design| editing::rename_layout(design, old, &name));
                typed.set(String::new());
            }
        }
    };
    let remove = {
        let old = chosen.clone();
        move |()| {
            if let Some(old) = &old {
                stage.write().layout = None;
                editor.change_design(|design| editing::remove_layout(design, old));
            }
        }
    };
    let mut add_by_click = add;
    let mut add_by_key = add;
    rsx! {
        section {
            h2 { {t("Макет", "Layout")} }
            div { class: "choices",
                Choice {
                    name: t("Основной", "Main"),
                    chosen: chosen.is_none(),
                    onclick: move |_| stage.write().layout = None,
                }
                for layout in design.layouts {
                    Choice {
                        key: "{layout}",
                        name: layout.clone(),
                        chosen: chosen.as_ref() == Some(&layout),
                        onclick: move |_| stage.write().layout = Some(layout.clone()),
                    }
                }
            }
            div { class: "layout-name",
                Input {
                    name: t("Имя макета", "Layout name"),
                    placeholder: t("Имя макета", "Layout name"),
                    value: typed(),
                    oninput: move |text| typed.set(text),
                    onkeydown: move |event: KeyboardEvent| {
                        if event.key() == Key::Enter {
                            add_by_key();
                        }
                    },
                }
                IconButton {
                    name: t("Добавить макет", "Add a layout"),
                    drawing: icon::ADD,
                    disabled: !can_use,
                    onclick: move |()| add_by_click(),
                }
                if chosen.is_some() {
                    IconButton {
                        name: t("Переименовать макет", "Rename the layout"),
                        drawing: icon::RENAME,
                        disabled: !can_use,
                        onclick: rename,
                    }
                    IconButton {
                        name: t("Удалить макет", "Delete the layout"),
                        drawing: icon::REMOVE,
                        onclick: remove,
                    }
                }
            }
            if chosen.is_some() {
                p { class: "hint",
                    {t(
                        "Правки сейчас меняют только этот макет.",
                        "Changes now affect this layout only.",
                    )}
                }
            }
        }
    }
}

#[component]
fn ParameterInput(parameter: Parameter) -> Element {
    let mut stage = editor().stage;
    let current = stage.read();
    let known = current.settings().parameters.get(&parameter.id);
    let value = known.copied().unwrap_or(parameter.default);
    let id = parameter.id.clone();
    let mut set = move |value: i32| {
        let mut stage = stage.write();
        stage.state_mut().parameters.insert(id.clone(), value);
    };
    if (parameter.min, parameter.max) == (0, 1) {
        return rsx! {
            label { class: "row",
                "{parameter.title}"
                input {
                    r#type: "checkbox",
                    checked: value == 1,
                    onchange: move |event| set(i32::from(event.checked())),
                }
            }
        };
    }
    rsx! {
        label { class: "row",
            "{parameter.title}"
            Input {
                kind: Kind::Range,
                name: "{parameter.title}",
                min: "{parameter.min}",
                max: "{parameter.max}",
                value: "{value}",
                oninput: move |text: String| {
                    if let Ok(value) = text.parse() {
                        set(value);
                    }
                },
            }
        }
    }
}
