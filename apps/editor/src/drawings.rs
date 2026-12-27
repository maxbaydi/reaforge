//! Свой рисунок вместо вида: файлы кадров и то, как рисунок ложится на место.

use catalog::Format;
use dioxus::prelude::*;
use project::{Drawing, Fit, Picture};

use crate::editor::editor;
use crate::fields::{CheckField, SelectField, SliderField};
use crate::files;
use crate::icon::{self, IconButton};
use crate::look::change;
use crate::text::t;

/// Кадр своего рисунка.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shot {
    Normal,
    Hover,
    Pressed,
    Pointer,
}

impl Shot {
    fn name(self) -> &'static str {
        match self {
            Self::Normal => t("Свой рисунок", "Own picture"),
            Self::Hover => t("Под указателем", "Hovered"),
            Self::Pressed => t("Нажата", "Pressed"),
            Self::Pointer => t("Указатель ручки", "Knob pointer"),
        }
    }

    fn get(self, drawing: &Drawing) -> Option<&String> {
        match self {
            Self::Normal => Some(&drawing.normal),
            Self::Hover => drawing.hover.as_ref(),
            Self::Pressed => drawing.pressed.as_ref(),
            Self::Pointer => drawing.pointer.as_ref(),
        }
    }

    fn set(self, picture: &mut Picture, file: Option<String>) {
        let drawing = picture.file.as_mut();
        match (self, file, drawing) {
            (Self::Normal, Some(file), _) => picture.draw(file),
            // Без основного рисунка остальные кадры ни к чему не относятся.
            (Self::Normal, None, _) => picture.file = None,
            (_, _, None) => {}
            (Self::Hover, file, Some(drawing)) => drawing.hover = file,
            (Self::Pressed, file, Some(drawing)) => drawing.pressed = file,
            (Self::Pointer, file, Some(drawing)) => drawing.pointer = file,
        }
    }
}

/// Рисунок из файла вместо вида.
#[component]
pub fn Drawings(image: String, format: Format, drawing: Option<Drawing>) -> Element {
    let mut shots = vec![Shot::Normal];
    if drawing.is_some() {
        match format {
            Format::Button => shots.extend([Shot::Hover, Shot::Pressed]),
            Format::Knob => shots.push(Shot::Pointer),
            _ => {}
        }
    }
    rsx! {
        for shot in shots {
            DrawingField {
                key: "{shot:?}",
                image: image.clone(),
                shot,
                file: drawing.as_ref().and_then(|drawing| shot.get(drawing)).cloned(),
            }
        }
        match drawing.filter(|drawing| drawing.ready.is_none()) {
            Some(drawing) if format == Format::Backdrop => rsx! {
                Laying { image, fit: drawing.fit, edge: drawing.edge }
            },
            Some(drawing) if matches!(format, Format::Groove(_)) => rsx! {
                CheckField {
                    name: t("Тянуть рисунок целиком", "Stretch the whole picture"),
                    value: drawing.whole,
                    onchange: move |whole| {
                        change(std::slice::from_ref(&image), "whole", |picture| {
                            if let Some(drawing) = &mut picture.file {
                                drawing.whole = whole;
                            }
                        });
                        editor().finish();
                    },
                }
            },
            _ => rsx! {},
        }
    }
}

/// Наибольший край рисунка, который не тянется.
const WIDEST_EDGE: f32 = 40.0;

/// Как свой рисунок фона ложится на место.
#[component]
fn Laying(image: String, fit: Fit, edge: f32) -> Element {
    let edit = move |what: &str, edit: &dyn Fn(&mut Drawing)| {
        change(std::slice::from_ref(&image), what, |picture| {
            if let Some(drawing) = &mut picture.file {
                edit(drawing);
            }
        });
    };
    let set_edge = edit.clone();
    rsx! {
        SelectField {
            name: t("Как уложить", "Fit"),
            options: Fit::ALL.map(|fit| fit_name(fit).to_owned()).to_vec(),
            chosen: Fit::ALL.iter().position(|known| *known == fit),
            onchange: move |index: usize| {
                edit("fit", &|drawing| drawing.fit = Fit::ALL[index]);
                editor().finish();
            },
        }
        SliderField {
            name: t("Не тянуть края", "Fixed edges"),
            value: edge,
            min: 0.0,
            max: WIDEST_EDGE,
            onchange: move |edge| set_edge("edge", &|drawing| drawing.edge = edge),
        }
    }
}

fn fit_name(fit: Fit) -> &'static str {
    match fit {
        Fit::Stretch => t("Растянуть", "Stretch"),
        Fit::Contain => t("Показать целиком", "Show whole"),
        Fit::Cover => t("Заполнить, лишнее срезать", "Fill and crop"),
        Fit::Tile => t("Повторять", "Repeat"),
    }
}

#[component]
fn DrawingField(image: String, shot: Shot, file: Option<String>) -> Element {
    let editor = editor();
    let images = vec![image];
    let choose = {
        let images = images.clone();
        move |_| {
            let images = images.clone();
            async move {
                let Some((name, file)) = files::pick_picture(editor, false).await else {
                    return;
                };
                editor.change(|project| {
                    let name = project.art.add_file(&name, file);
                    editing::change_pictures(project, &images, |picture| {
                        shot.set(picture, Some(name.clone()));
                    });
                });
            }
        }
    };
    let remove = move |()| {
        change(&images, "drawing", |picture| shot.set(picture, None));
        editor.finish();
    };
    rsx! {
        div { class: "property",
            div { class: "field",
                span { {shot.name()} }
                button { class: "swatch", "aria-label": shot.name(), onclick: choose,
                    match &file {
                        Some(file) => file.as_str(),
                        None => t("Выбрать…", "Choose…"),
                    }
                }
            }
            if file.is_some() {
                IconButton {
                    name: t("Убрать рисунок", "Remove the picture"),
                    drawing: icon::RESET,
                    onclick: remove,
                }
            }
        }
    }
}
