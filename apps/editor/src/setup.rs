//! Шрифты, размеры и параметры темы.

use dioxus::prelude::*;
use project::{MAX_FONTS, Parameter, Settings};
use theme_io::Font;

use crate::editor::editor;
use crate::fields::{CheckField, NumberField, PaintField, SelectField, TextField};
use crate::icon::{self, Icon, IconButton};
use crate::text::t;

/// Имя списка подсказок со шрифтами компьютера.
const FACES: &str = "faces";
const WEIGHTS: [u16; 3] = [400, 600, 700];

/// Целое число от нуля: в таком виде размеры хранит тема.
fn whole(value: f32) -> u32 {
    value.round().max(0.0) as u32
}

#[component]
pub fn Fonts() -> Element {
    let editor = editor();
    let fonts = editor.fonts.read();
    let faces = use_hook(art::font_faces);
    let can_remove = fonts.len() > 1;
    rsx! {
        section {
            h2 { {t("Шрифты", "Fonts")} }
            datalist { id: FACES,
                for face in faces {
                    option { key: "{face}", value: "{face}" }
                }
            }
            for (index , font) in fonts.iter().cloned().enumerate() {
                FontFields { key: "{index}", index, font, can_remove }
            }
            if fonts.len() < MAX_FONTS {
                button { class: "add", onclick: move |_| editor.change(editing::add_font),
                    Icon { drawing: icon::ADD }
                    {t("Добавить шрифт", "Add a font")}
                }
            }
        }
    }
}

#[component]
fn FontFields(index: usize, font: Font, can_remove: bool) -> Element {
    let editor = editor();
    let edit = move |what: &str, change: &dyn Fn(&mut Font)| {
        editor.continue_theme(&format!("font {index} {what}"), |project| {
            if let Some(font) = project.fonts.get_mut(index) {
                change(font);
            }
        });
    };
    let weights = [
        t("Обычный", "Regular"),
        t("Полужирный", "Semibold"),
        t("Жирный", "Bold"),
    ];
    rsx! {
        div { class: "card",
            TextField {
                name: t("Шрифт", "Font"),
                value: font.face.clone(),
                list: FACES,
                onchange: move |face: String| edit("face", &|font| font.face.clone_from(&face)),
            }
            NumberField {
                name: t("Размер", "Size"),
                value: Some(f32::from(font.size)),
                // Нулевого размера у шрифта не бывает.
                onchange: move |size: f32| edit("size", &|font| font.size = whole(size).max(1) as u16),
            }
            SelectField {
                name: t("Толщина", "Weight"),
                options: weights.map(str::to_owned).to_vec(),
                chosen: WEIGHTS.iter().position(|weight| *weight == font.weight),
                onchange: move |at: usize| {
                    edit("weight", &|font| font.weight = WEIGHTS[at]);
                    editor.finish();
                },
            }
            CheckField {
                name: t("Курсив", "Italic"),
                value: font.italic,
                onchange: move |italic| {
                    edit("italic", &|font| font.italic = italic);
                    editor.finish();
                },
            }
            if can_remove {
                IconButton {
                    name: t("Удалить шрифт", "Delete the font"),
                    drawing: icon::REMOVE,
                    onclick: move |()| editor.change(|project| editing::remove_font(project, index)),
                }
            }
        }
    }
}

type Size = (&'static str, u32, fn(&mut Settings) -> &mut u32);

#[component]
pub fn Sizes() -> Element {
    let editor = editor();
    let document = editor.document.read();
    let settings = &document.project().settings;
    let [strip, small, medium, full] = settings.track_heights;
    let sizes: [Size; 8] = [
        (
            t("Высота трека: полоса", "Track height: strip"),
            strip,
            |settings| &mut settings.track_heights[0],
        ),
        (
            t("Высота трека: малая", "Track height: small"),
            small,
            |settings| &mut settings.track_heights[1],
        ),
        (
            t("Высота трека: средняя", "Track height: medium"),
            medium,
            |settings| &mut settings.track_heights[2],
        ),
        (
            t("Высота трека: полная", "Track height: full"),
            full,
            |settings| &mut settings.track_heights[3],
        ),
        (
            t("Мастер, не ниже", "Master, at least"),
            settings.min_master_height,
            |settings| &mut settings.min_master_height,
        ),
        (
            t("Микшер, не ниже", "Mixer, at least"),
            settings.min_mixer_height,
            |settings| &mut settings.min_mixer_height,
        ),
        (
            t("Огибающая, не ниже", "Envelope, at least"),
            settings.min_envelope_height,
            |settings| &mut settings.min_envelope_height,
        ),
        (
            t("Отступ в папке", "Folder indent"),
            settings.folder_indent,
            |settings| &mut settings.folder_indent,
        ),
    ];
    rsx! {
        section {
            h2 { {t("Размеры", "Sizes")} }
            for (index , (name , value , place)) in sizes.into_iter().enumerate() {
                NumberField {
                    key: "{index}",
                    name,
                    value: Some(value as f32),
                    onchange: move |value| {
                        editor
                            .continue_theme(
                                &format!("size {index}"),
                                |project| *place(&mut project.settings) = whole(value),
                            );
                    },
                }
            }
            PaintField {
                name: t("Цвет отступа в папке", "Folder indent color"),
                value: Some(settings.folder_shade),
                onchange: move |shade| {
                    editor.continue_theme("folder shade", |project| project.settings.folder_shade = shade);
                },
            }
        }
    }
}

/// Переключатели и числа, которые пользователь темы меняет внутри REAPER.
#[component]
pub fn Parameters() -> Element {
    let editor = editor();
    let document = editor.document.read();
    let parameters = &document.project().parameters;
    rsx! {
        section {
            h2 { {t("Параметры темы", "Theme parameters")} }
            for parameter in parameters.iter().cloned() {
                ParameterFields { key: "{parameter.id}", parameter }
            }
            button {
                class: "add",
                onclick: move |_| {
                    let title = t("Новый параметр", "New parameter");
                    editor.change(|project| drop(editing::add_parameter(project, title)));
                },
                Icon { drawing: icon::ADD }
                {t("Добавить параметр", "Add a parameter")}
            }
            p { class: "hint",
                {t(
                    "Параметр становится условием в правилах, а в REAPER его меняют в настройках темы.",
                    "A parameter can be a condition of a rule. In REAPER it is changed in the theme settings.",
                )}
            }
        }
    }
}

#[component]
fn ParameterFields(parameter: Parameter) -> Element {
    let editor = editor();
    let id = parameter.id.clone();
    let edit = {
        let id = id.clone();
        move |what: &str, change: &dyn Fn(&mut Parameter)| {
            editor.continue_theme(&format!("parameter {id} {what}"), |project| {
                let mut known = project.parameters.iter_mut();
                if let Some(parameter) = known.find(|known| known.id == id) {
                    change(parameter);
                }
            });
        }
    };
    let (set_title, set_default) = (edit.clone(), edit.clone());
    let (set_min, set_max) = (edit.clone(), edit);
    let (rename, remove) = (id.clone(), id.clone());
    let own_name = t("Имя в файле темы", "Name in the theme file");
    rsx! {
        div { class: "card",
            TextField {
                name: t("Название параметра", "Parameter title"),
                value: parameter.title.clone(),
                onchange: move |title: String| {
                    set_title("title", &|parameter| parameter.title.clone_from(&title));
                },
            }
            label { class: "field",
                span { {own_name} }
                input {
                    r#type: "text",
                    "aria-label": own_name,
                    value: "{id}",
                    // Имя, которое REAPER не примет, остаётся прежним.
                    onchange: move |event| {
                        editor
                            .change(|project| {
                                editing::rename_parameter(project, &rename, event.value().trim());
                            });
                    },
                }
            }
            NumberField {
                name: t("По умолчанию", "Default"),
                value: Some(parameter.default as f32),
                onchange: move |value: f32| {
                    set_default(
                        "default",
                        &|parameter| {
                            parameter.default = (value as i32).clamp(parameter.min, parameter.max);
                        },
                    );
                },
            }
            NumberField {
                name: t("Наименьшее", "Minimum"),
                value: Some(parameter.min as f32),
                onchange: move |value: f32| {
                    set_min("min", &|parameter| parameter.min = (value as i32).min(parameter.default));
                },
            }
            NumberField {
                name: t("Наибольшее", "Maximum"),
                value: Some(parameter.max as f32),
                onchange: move |value: f32| {
                    set_max("max", &|parameter| parameter.max = (value as i32).max(parameter.default));
                },
            }
            IconButton {
                name: t("Удалить параметр", "Delete the parameter"),
                drawing: icon::REMOVE,
                onclick: move |()| {
                    editor.change(|project| editing::remove_parameter(project, &remove));
                },
            }
        }
    }
}
