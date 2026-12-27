//! Эталон поверх холста: полупрозрачный снимок образца лежит прямо на своей теме,
//! и расхождения видны без переноса взгляда.

use dioxus::prelude::*;

use crate::editor::editor;
use crate::text::t;

/// Насколько эталон непрозрачен, пока это не поменяли.
const OPACITY: f64 = 0.5;
/// Увеличение, пока в панели эталона выбрано «Вписать»: точка в точку.
const OWN_SIZE: f64 = 1.0;

/// Где лежит наложенный эталон и насколько он виден.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Overlay {
    /// Левый верхний угол от угла холста, в точках окна.
    pub x: f64,
    pub y: f64,
    pub opacity: f64,
    /// Мышь двигает эталон, а не работает с холстом под ним.
    pub is_held: bool,
}

impl Default for Overlay {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            opacity: OPACITY,
            is_held: false,
        }
    }
}

/// Откуда тянут: указатель и угол эталона в начале движения.
#[derive(Clone, Copy, PartialEq)]
struct Grip {
    pointer: (f64, f64),
    corner: (f64, f64),
}

#[component]
pub fn Overlaid() -> Element {
    let editor = editor();
    let mut overlay = editor.overlay;
    let mut grip = use_signal(|| None::<Grip>);
    let Some(shown) = overlay().filter(|_| editor.has_reference()) else {
        return rsx! {};
    };
    let source = editor
        .snapshot
        .read()
        .as_ref()
        .map(|snapshot| snapshot.source().to_owned());
    let zoom = (editor.zoom)().unwrap_or(OWN_SIZE);
    let Overlay {
        x,
        y,
        opacity,
        is_held,
    } = shown;
    rsx! {
        img {
            class: "overlay",
            class: if is_held { "held" },
            role: "img",
            "aria-label": t("Эталон поверх холста", "Reference over the canvas"),
            draggable: false,
            src: source,
            style: "left:{x}px;top:{y}px;opacity:{opacity};--zoom:{zoom}",
            onpointerdown: move |event| {
                let at = event.client_coordinates();
                grip.set(Some(Grip { pointer: (at.x, at.y), corner: (x, y) }));
            },
            onpointermove: move |event| {
                if let Some(Grip { pointer, corner }) = grip() {
                    let at = event.client_coordinates();
                    overlay.set(Some(Overlay {
                        x: corner.0 + at.x - pointer.0,
                        y: corner.1 + at.y - pointer.1,
                        ..shown
                    }));
                }
            },
            onpointerup: move |_| grip.set(None),
            onpointerleave: move |_| grip.set(None),
        }
    }
}
