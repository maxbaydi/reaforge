//! Верх меню правой кнопки: частые цвета и несколько настроек, за которыми
//! приходят чаще всего.

use catalog::{Format, Property};
use dioxus::prelude::*;
use project::{Paint, Shape, Value, color_key};

use crate::colors::{KeyField, key_name, key_paint, paint_key};
use crate::editor::editor;
use crate::inspector::kind;
use crate::look::{Basics, change};
use crate::meter::MeterScale;
use crate::paint::FrequentColors;
use crate::shape::QuickSettings;
use crate::skins::{ItemQuick, Scope, first_name, worn};
use crate::stage::Page;
use crate::subject::Subject;
use crate::swap::Goal;
use crate::text::t;
use crate::tint::TrackTint;

/// Клип и выделенный клип: ключ цвета и картинка поверх него.
pub const CLIPS: [(&str, &str); 2] = [
    ("col_mi_bg", "item_bg"),
    ("col_tr1_itembgsel", "item_bg_sel"),
];

/// Картинка клипа, если выбран он.
pub fn clip_image(key: Option<&str>) -> Option<&'static str> {
    let mut clips = CLIPS.into_iter();
    clips
        .find(|(known, _)| Some(*known) == key)
        .map(|(_, image)| image)
}

#[component]
pub fn Quick() -> Element {
    let editor = editor();
    if editor.stage.read().page == Page::Colors {
        return rsx! {
            ColorQuick {}
        };
    }
    let subject = Subject::new(&editor);
    let (panel, design) = (editor.panel(), editor.design());
    let selection = editor.selection.read().clone();
    let kinds = subject.kinds(&editor);
    let is_plate = |(format, _): &&(Format, Vec<String>)| *format == Format::Backdrop;
    let look = kinds.iter().find(|kind| !is_plate(kind)).cloned();
    let own = |id: &String| design.elements.iter().find(|element| element.id == *id);
    let has_ink = |id: &String| {
        let custom = own(id).and_then(|element| element.custom.as_ref());
        kind(&design, panel, id).accepts(Property::Color)
            && custom.is_none_or(|custom| !custom.text.is_empty())
    };
    let is_text = !selection.is_empty() && selection.iter().all(has_ink);
    // У подложки и готового рисунка своего цвета букв нет: главный цвет — фон.
    let has_ground = |id: &String| {
        let is_blank = |element: &project::Element| match element.is_picture() {
            true => {
                let image = catalog::custom_image(panel, id);
                let document = editor.document.read();
                let picture = document.project().art.images.get(&image);
                picture.is_some_and(|picture| picture.file.is_some())
            }
            false => element.custom.is_some() && !element.is_button(),
        };
        !has_ink(id) && own(id).is_some_and(is_blank)
    };
    let is_ground = !selection.is_empty() && selection.iter().all(has_ground);
    // У надписи главный цвет — цвет букв, а не пластины под ними.
    let has_plate = !is_text && !is_ground;
    let look = look.or_else(|| kinds.iter().find(is_plate).filter(|_| has_plate).cloned());
    let shown = subject
        .goal
        .as_ref()
        .and_then(|goal| editor.shown_button(goal));
    let is_lit = |slot: &art::Slot| Some(&slot.image) == shown.as_ref() && slot.is_lit();
    let lit = subject.slots.iter().find(|slot| is_lit(slot));
    let lit = lit.map(|slot| slot.image.clone());
    let is_frame = subject.goal.is_none() && selection.is_empty();
    let single = match &subject.goal {
        Some(Goal::Element(_, id)) => Some(id.clone()),
        _ => None,
    };
    rsx! {
        h1 { class: "subject", "{subject.title}" }
        match look {
            Some((format, images)) => rsx! {
                LookQuick { format, images, lit, is_frame }
            },
            None if is_text || is_ground => {
                let property = if is_text { Property::Color } else { Property::Background };
                rsx! {
                    InkQuick { ids: selection, property }
                    if let Some(id) = single {
                        Basics { id, has_look: !subject.chosen.is_empty(), except: property }
                    }
                }
            }
            None => rsx! {},
        }
    }
}

/// Цвет и форма того, что нарисовано картинками.
#[component]
fn LookQuick(
    format: Format,
    images: Vec<String>,
    /// Видимая картинка кнопки, если та сейчас горит.
    lit: Option<String>,
    /// Это фон самой панели.
    is_frame: bool,
) -> Element {
    let editor = editor();
    // Цвет достаётся одной кнопке, пока человек сам не выберет всех.
    let mut for_all = use_signal(|| false);
    let document = editor.document.read();
    let project = document.project();
    let skin = worn(project, &images[0], format);
    let shape = skin.as_ref().map(|(skin, _)| &skin.shape);
    // Цвет горящей кнопки — цвет её лампы: общий вид о нём не знает.
    let lit = lit.filter(|_| matches!(shape, Some(Shape::Button(skin)) if skin.lit_face));
    let value = match &lit {
        Some(image) => project
            .art
            .images
            .get(image)
            .and_then(|picture| picture.face),
        None => shape.and_then(Shape::main_paint),
    };
    let set = {
        let images = images.clone();
        move |paint: Paint| match &lit {
            Some(image) => change(std::slice::from_ref(image), "face", |picture| {
                picture.face = Some(paint);
            }),
            None => editor.continue_theme(&format!("paint {}", images.join(" ")), |project| {
                if for_all() {
                    editing::paint_all(project, &images, format, paint);
                } else {
                    editing::paint(project, &images, format, first_name(format), paint);
                }
            }),
        }
    };
    rsx! {
        FrequentColors { value, onchange: set }
        if is_frame {
            TrackTint {}
        }
        if let Some((skin, is_known)) = skin {
            QuickSettings { skin: skin.clone() }
            if is_known {
                Scope {
                    id: skin.id,
                    format,
                    images,
                    onchoose: move |all| for_all.set(all),
                }
            }
        }
        MeterScale {}
    }
}

/// Главный цвет выделенного: букв или фона.
#[component]
fn InkQuick(ids: Vec<String>, property: Property) -> Element {
    let editor = editor();
    let design = editor.design();
    let view = editor.view.read();
    let first = ids.first().and_then(|id| editing::style(&design, id));
    let value = first.and_then(|style| editing::read(style, &view, property));
    let value = match value {
        Some(Value::Paint(paint)) => Some(paint),
        _ => None,
    };
    let set = move |paint: Paint| {
        let view = editor.view.peek().clone();
        editor.continue_design(&format!("{property:?} {}", ids.join(" ")), |design| {
            for id in &ids {
                if let Some(style) = editing::style_mut(design, id) {
                    let target = editing::Target::Visible;
                    editing::write(style, &view, target, property, Value::Paint(paint));
                }
            }
        });
    };
    rsx! {
        FrequentColors { value, track: editor.panel().is_track(), onchange: set }
    }
}

/// Цвет окна, а у клипа — и его форма.
#[component]
fn ColorQuick() -> Element {
    let editor = editor();
    let Some(key) = editor.search.read().key else {
        return rsx! {};
    };
    let is_clip = clip_image(Some(key)).is_some();
    let title = match color_key(key) {
        _ if is_clip => t("Клип", "Clip"),
        Some(known) => key_name(known),
        None => key,
    };
    let value = key_paint(editor.document.read().project(), key);
    rsx! {
        h1 { class: "subject", {title} }
        FrequentColors { value, opaque: true, onchange: move |paint| paint_key(key, paint) }
        if is_clip {
            KeyField { of: "col_tr1_peaks", title: t("Волна", "Waveform") }
            ItemQuick {}
        }
    }
}
