//! Отдельные картинки темы: образец, полоса прокрутки, фон во всё место.

use catalog::{Axis, Format};
use dioxus::prelude::*;

use crate::Gallery;

/// До какой длины растянут образец картинки без своего размера.
const STRETCHED: f32 = 28.0;
/// Наибольший размер движка в списке картинок.
const HANDLE: f32 = 56.0;

/// Одна картинка темы. Пока показа с этой картинкой нет, места не занимает.
#[component]
pub fn Thumb(
    image: String,
    gallery: Gallery,
    /// Размер образца вместо обычного.
    size: Option<(f32, f32)>,
) -> Element {
    let Some(shot) = gallery.shot(&image) else {
        return rsx! {};
    };
    let kind = match shot.format {
        Format::Button => "rf-states",
        Format::Strip(_) => "rf-strip",
        Format::Thumb(Axis::Horizontal) => "rf-handle across",
        Format::Thumb(Axis::Vertical) => "rf-handle along",
        _ => "",
    };
    // Картинка, которую REAPER растягивает, в своём размере почти не видна.
    let usual = match shot.format {
        Format::Groove(Axis::Horizontal) | Format::Row => (STRETCHED, shot.height),
        Format::Groove(Axis::Vertical) => (shot.width, STRETCHED),
        Format::Backdrop | Format::Item | Format::Well | Format::Overlay => {
            (STRETCHED, STRETCHED / 2.0)
        }
        // От заливки за движком виден только её конец у самого движка.
        Format::Thumb(_) => (shot.width.min(HANDLE), shot.height.min(HANDLE)),
        _ => (shot.width, shot.height),
    };
    let (width, height) = size.unwrap_or(usual);
    rsx! {
        i {
            class: "rf-picture rf-image {kind} {shot.class}",
            style: "width:{width}px;height:{height}px",
        }
    }
}

/// Полоса прокрутки во всё отведённое место. Картинка темы порезана так же, как
/// её режет REAPER: стрелки, полоса, ползунок с неподвижными концами, «плюс» и
/// «минус».
#[component]
pub fn ScrollBar(
    /// Карта частей: у аранжировки и редактора MIDI она бывает своя.
    image: String,
    gallery: Gallery,
    vertical: bool,
) -> Element {
    let Some(shot) = gallery.shot(&image) else {
        return rsx! {};
    };
    let (axis, back, forth) = match vertical {
        false => ("across", "left", "right"),
        true => ("along", "up", "down"),
    };
    rsx! {
        div { class: "rf-scroll {axis} {shot.class}",
            i { class: back }
            div { class: "track",
                div { class: "thumb",
                    i { class: "first" }
                    i { class: "body" }
                    i { class: "last" }
                }
            }
            i { class: forth }
            i { class: "plus" }
            i { class: "minus" }
        }
    }
}

/// Картинка, растянутая на всё место под ней.
#[component]
pub fn Cover(image: String, gallery: Gallery) -> Element {
    let shot = gallery.shot(&image);
    let class = shot.map(|shot| shot.class.clone()).unwrap_or_default();
    rsx! {
        i { class: "rf-image {class}" }
    }
}
