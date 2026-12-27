//! Вкладка «Вид»: чем нарисованы выбранный элемент или кнопка окна.

use art::Slot;
use catalog::{Format, Kind, Property, Window, window_image};
use dioxus::prelude::*;
use preview::Thumb;
use project::{Picture, Project, suits};

use crate::drawings::Drawings;
use crate::editor::editor;
use crate::fields::{SelectField, Source};
use crate::glyph::GlyphField;
use crate::icon::{self, Icon, IconButton};
use crate::inspector::{is_needed, kind};
use crate::meter::MeterScale;
use crate::more::More;
use crate::paint::PaintField;
use crate::property::{PropertyRow, Shown};
use crate::signs;
use crate::skins::{SkinBasics, SkinDetails, SkinList};
use crate::stage::Page;
use crate::subject::Subject;
use crate::swap::Goal;
use crate::text::t;
use crate::tint::TrackTint;
use crate::tools::Tools;
use crate::unseen::Unseen;

#[component]
pub fn Look() -> Element {
    let editor = editor();
    let open: Signal<Option<String>> = use_signal(|| None);
    let subject = Subject::new(&editor);
    let page = editor.stage.read().page;
    if page == Page::Buttons && subject.goal.is_none() {
        return rsx! {
            WindowSkins {}
            More {
                SkinList { open }
            }
        };
    }
    let icons = subject.icons(&editor);
    let glyph = {
        let document = editor.document.read();
        let pictures = pictures(document.project(), &icons);
        shared(&pictures, |picture| picture.glyph.clone())
    };
    let kinds = subject.kinds(&editor);
    let Subject {
        goal,
        title,
        slots,
        chosen,
        ..
    } = subject;
    // У рисунка и у фона окна главное — сам рисунок, у остальных он в
    // «Дополнительно».
    let picture = {
        let design = editor.design();
        let is_picture = match &goal {
            Some(Goal::Element(_, id)) => {
                let mut elements = design.elements.iter();
                elements.any(|element| element.id == *id && element.is_picture())
            }
            Some(Goal::Button(_)) => slots.iter().all(|slot| slot.format == Format::Backdrop),
            None => false,
        };
        let first = slots.first().filter(|_| is_picture);
        first.map(|slot| slot.image.clone())
    };
    let selected = editor.selection.read();
    let is_frame = page == Page::Panel && selected.is_empty();
    // Открыт один вид: либо фона панели, либо выбранный в списке.
    let has_looks = !is_frame || open.read().is_none();
    rsx! {
        h1 { class: "subject", "{title}" }
        // Несколько элементов вместе чаще всего выравнивают и собирают.
        if page == Page::Panel && selected.len() > 1 {
            Tools { ids: selected.clone() }
        }
        if !icons.is_empty() {
            GlyphField { images: icons, value: glyph }
        }
        if has_looks {
            for (format , images) in kinds.clone() {
                SkinBasics { key: "{format:?}", format, images }
            }
        }
        if is_frame && has_looks {
            TrackTint {}
        }
        MeterScale {}
        if let Some(image) = &picture {
            Pictures { key: "{image}", slots: slots.clone() }
        }
        match goal {
            Some(Goal::Element(_, id)) => rsx! {
                Unseen { id: id.clone() }
                Basics { id, has_look: !chosen.is_empty() }
            },
            Some(Goal::Button(image)) => rsx! {
                Extra { image }
            },
            None => rsx! {},
        }
        More {
            if slots.len() > 1 {
                States { slots }
            }
            if let Some(first) = chosen.first().filter(|_| picture.is_none()) {
                Pictures { key: "{first.image}", slots: chosen.clone() }
            }
            if has_looks {
                for (format , images) in kinds {
                    SkinDetails { key: "{format:?}", format, images }
                }
            }
            if is_frame {
                SkinList { open }
            }
        }
    }
}

/// О картинке, без которой REAPER обходится: чем он её заменяет и как это вернуть.
#[component]
fn Extra(image: String) -> Element {
    let editor = editor();
    let known = window_image(&image).filter(|known| known.is_extra);
    let Some(known) = known else {
        return rsx! {};
    };
    if editor.is_own(&image) {
        return rsx! {
            button {
                class: "add",
                onclick: move |_| editor.restore(std::slice::from_ref(&image)),
                Icon { drawing: icon::RESET }
                {t("Вернуть, как рисует REAPER", "Back to what REAPER draws")}
            }
        };
    }
    rsx! {
        p { class: "hint",
            match known.base {
                Some(_) => t(
                    "Пока вы её не поменяете, REAPER берёт такую же картинку панели или общую для всех окон.",
                    "Until you change it, REAPER takes the same picture of a panel or the one common to all windows.",
                ),
                None => t(
                    "Пока вы её не поменяете, это место REAPER рисует сам.",
                    "Until you change it, REAPER draws this place itself.",
                ),
            }
            if catalog::partners(&image).len() > 1 {
                " "
                {t(
                    "Вместе с ней в тему попадут соседние состояния: по одной REAPER их не берёт.",
                    "Its neighbours get into the theme with it: REAPER does not take them one by one.",
                )}
            }
        }
    }
}

/// Свойства, за которыми приходят чаще всего.
const BASICS: [Property; 11] = [
    Property::Marks,
    Property::MarksWidth,
    Property::Color,
    Property::Background,
    Property::Font,
    Property::MarginLeft,
    Property::MarginRight,
    Property::RowHeight,
    Property::Gap,
    Property::Width,
    Property::Height,
];

/// Цвет, шрифт и размер элемента рядом с его видом.
#[component]
pub fn Basics(
    id: String,
    has_look: bool,
    /// Это свойство уже показано рядом.
    except: Option<Property>,
) -> Element {
    let editor = editor();
    let (panel, design) = (editor.panel(), editor.design());
    let Some(style) = editing::style(&design, &id) else {
        return rsx! {};
    };
    let view = editor.view.read();
    let rule = (editor.rule)().filter(|rule| *rule < style.rules.len());
    let kind = kind(&design, panel, &id);
    let images = editor.document.read().project().art.images.clone();
    // Свою картинку фона цвет под ней только испортил бы.
    let slots = editor.slots.read();
    let mut own = slots.iter().filter(|slot| slot.element == id);
    let element = design.elements.iter().find(|element| element.id == id);
    let own_part = element.and_then(|element| element.custom.as_ref());
    // Рисунок цвет не закрывает, а перекрашивает.
    let is_picture = element.is_some_and(|element| element.is_picture());
    let is_covered = has_look && !is_picture && own.any(|slot| images.contains_key(&slot.image));
    let shown = BASICS
        .into_iter()
        .filter(|property| kind.accepts(*property) && is_needed(kind, style, own_part, *property));
    let shown = shown.filter(|property| *property != Property::Background || !is_covered);
    let shown = shown.filter(|property| except != Some(*property));
    rsx! {
        div { class: "basics",
            for property in shown {
                PropertyRow {
                    key: "{property:?}",
                    id: id.clone(),
                    property,
                    is_inside: editing::parent(&design, &id).is_some(),
                    is_track: panel.is_track(),
                    shown: Shown::new(style, &view, rule, property),
                }
            }
            if kind == Kind::StatusText {
                p { class: "hint",
                    {t(
                        "Размер букв REAPER подбирает сам: чем больше поле, тем крупнее время.",
                        "REAPER sizes the text itself: the larger the field, the larger the time.",
                    )}
                }
            }
        }
    }
}

/// Состояния элемента: все сразу или одно.
#[component]
fn States(slots: Vec<Slot>) -> Element {
    let editor = editor();
    let mut picture = editor.picture;
    let gallery = editor.gallery.read();
    let Ok(gallery) = gallery.as_ref() else {
        return rsx! {};
    };
    rsx! {
        div { class: "states",
            button {
                "aria-pressed": "{picture.read().is_none()}",
                onclick: move |_| picture.set(None),
                {t("Все", "All")}
            }
            for slot in slots {
                button {
                    key: "{slot.image}",
                    title: signs::state(slot.state),
                    "aria-label": signs::state(slot.state),
                    "aria-pressed": "{picture.read().as_ref() == Some(&slot.image)}",
                    onclick: {
                        let image = slot.image.clone();
                        move |_| picture.set(Some(image.clone()))
                    },
                    Thumb { image: slot.image.clone(), gallery: gallery.clone() }
                }
            }
        }
    }
}

/// Правка картинок, которая продолжается, пока поле не потеряло фокус.
pub fn change(images: &[String], what: &str, edit: impl FnMut(&mut Picture)) {
    let action = format!("{what} {}", images.join(" "));
    editor().continue_theme(&action, |project| {
        editing::change_pictures(project, images, edit);
    });
}

/// Значение, одинаковое у всех картинок. `None` — они различаются.
fn shared<T: PartialEq>(pictures: &[Picture], read: impl Fn(&Picture) -> T) -> Option<T> {
    let mut values = pictures.iter().map(read);
    let first = values.next()?;
    values.all(|value| value == first).then_some(first)
}

fn pictures(project: &Project, images: &[String]) -> Vec<Picture> {
    let known = images.iter().map(|image| project.art.images.get(image));
    known
        .map(|picture| picture.cloned().unwrap_or_default())
        .collect()
}

/// Чем эти картинки отличаются от общего вида.
#[component]
fn Pictures(slots: Vec<Slot>) -> Element {
    let editor = editor();
    let images: Vec<String> = slots.iter().map(|slot| slot.image.clone()).collect();
    let document = editor.document.read();
    let project = document.project();
    let pictures = pictures(project, &images);
    let format = slots[0].format;
    let is_same = slots.iter().all(|slot| slot.format == format);
    let is_button = is_same && format == Format::Button;
    let has_face = is_button || is_same && matches!(format, Format::Row | Format::Backdrop);
    let has_drawing = shared(&pictures, |picture| picture.file.clone());
    rsx! {
        if has_face {
            Tint {
                name: t("Свой цвет фона", "Own background"),
                images: images.clone(),
                value: shared(&pictures, |picture| picture.face).flatten(),
                part: Part::Face,
            }
        }
        if is_button {
            Tint {
                name: t("Свой цвет иконки", "Own icon color"),
                images: images.clone(),
                value: shared(&pictures, |picture| picture.ink).flatten(),
                part: Part::Ink,
            }
        }
        if is_same && images.len() == 1 {
            Drawings { image: images[0].clone(), format, drawing: has_drawing.flatten() }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Face,
    Ink,
}

/// Свой цвет картинки поверх вида.
#[component]
fn Tint(
    name: &'static str,
    images: Vec<String>,
    value: Option<project::Paint>,
    part: Part,
) -> Element {
    let editor = editor();
    let set = {
        let images = images.clone();
        move |paint| {
            change(&images, name, |picture| match part {
                Part::Face => picture.face = paint,
                Part::Ink => picture.ink = paint,
            });
        }
    };
    let reset = set.clone();
    rsx! {
        div { class: "property",
            PaintField {
                name,
                value,
                source: if value.is_some() { Source::Own } else { Source::Inherited },
                onchange: move |paint| set(Some(paint)),
            }
            if value.is_some() {
                IconButton {
                    name: t("Убрать значение", "Clear the value"),
                    drawing: icon::RESET,
                    onclick: move |()| {
                        reset(None);
                        editor.finish();
                    },
                }
            }
        }
    }
}

/// Вид кнопок каждого окна, пока кнопка не выбрана.
#[component]
fn WindowSkins() -> Element {
    let editor = editor();
    let document = editor.document.read();
    let art = &document.project().art;
    let skins = art.skins.iter();
    let skins: Vec<String> = skins
        .filter(|skin| suits(&skin.shape, Format::Button))
        .map(|skin| skin.id.clone())
        .collect();
    let options = [t("Общий", "Common").to_owned()];
    let options: Vec<String> = options.into_iter().chain(skins.iter().cloned()).collect();
    rsx! {
        section {
            h2 { {t("Вид кнопок", "Button looks")} }
            for window in Window::ALL.into_iter().filter(|window| window.has_buttons()) {
                SelectField {
                    key: "{window:?}",
                    name: signs::window(window),
                    options: options.clone(),
                    chosen: match art.windows.get(&window) {
                        Some(skin) => skins.iter().position(|known| known == skin).map(|at| at + 1),
                        None => Some(0),
                    },
                    onchange: {
                        let skins = skins.clone();
                        move |index: usize| {
                            let skin = index.checked_sub(1).map(|at| skins[at].clone());
                            editor.change(|project| {
                                let windows = &mut project.art.windows;
                                match &skin {
                                    Some(skin) => drop(windows.insert(window, skin.clone())),
                                    None => drop(windows.remove(&window)),
                                }
                            });
                        }
                    },
                }
            }
            p { class: "hint",
                {t(
                    "Нажмите кнопку на холсте, чтобы поменять её иконку, цвет или рисунок.",
                    "Click a button on the canvas to change its icon, color or picture.",
                )}
            }
        }
    }
}
