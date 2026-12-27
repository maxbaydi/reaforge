//! Эталон: снимок программы-образца стоит над холстом, пока по нему собирают тему.
//! С него же берёт цвета пипетка и подбирается палитра.

use dioxus::prelude::*;

use crate::crop::CropHint;
use crate::editor::{Editor, editor};
use crate::fields::Choice;
use crate::icon::{self, IconButton};
use crate::overlay::Overlay;
use crate::settings;
use crate::snapshot::ask_snapshot;
use crate::text::t;

/// Увеличение эталона. Точки образца остаются точками: по ним целятся пипеткой.
const ZOOMS: [f64; 3] = [1.0, 2.0, 4.0];
/// Прозрачнее наложенный эталон не бывает: иначе его не найти.
const FAINTEST: f64 = 0.1;
/// С какого увеличения точки показаны без сглаживания.
const CRISP: f64 = 2.0;

/// Ширина картинки в её собственных точках.
const WIDTH: &str = r#"dioxus.send(document.querySelector(".reference img")?.naturalWidth ?? 0)"#;

impl Editor {
    /// Ставит снимок над холстом и запоминает его файл до следующего запуска.
    pub fn keep_reference(mut self) {
        self.question.set(None);
        self.reference.set(true);
        self.remember_reference();
    }

    pub fn hide_reference(mut self) {
        self.reference.set(false);
        self.remember_reference();
    }

    /// Запоминается только эталон, который сейчас показан и взят из файла:
    /// вставленный из буфера после перезапуска взять неоткуда.
    pub fn remember_reference(self) {
        let snapshot = self.snapshot.peek();
        let file = snapshot.as_ref().and_then(|snapshot| snapshot.file());
        let file = file
            .filter(|_| *self.reference.peek())
            .map(ToOwned::to_owned);
        settings::change(|settings| settings.reference = file);
    }

    /// Показывает эталон; если снимка ещё нет, просит его файл.
    pub fn show_reference(mut self) {
        self.reference.set(true);
        if self.snapshot.peek().is_some() {
            self.remember_reference();
        } else {
            spawn(async move {
                ask_snapshot(self).await;
                // Файл не выбрали — показывать нечего.
                if self.snapshot.peek().is_none() {
                    self.reference.set(false);
                }
            });
        }
    }

    /// Есть ли что показать над холстом.
    pub fn has_reference(self) -> bool {
        *self.reference.read() && self.snapshot.read().is_some()
    }
}

/// Место на картинке эталона, в точках окна.
type Point = (f64, f64);

/// Эталон над холстом.
#[component]
pub fn Reference() -> Element {
    let editor = editor();
    let source = use_memo(move || {
        let snapshot = editor.snapshot.read();
        let shown = snapshot.as_ref().filter(|_| *editor.reference.read());
        shown.map(|snapshot| snapshot.source().to_owned())
    });
    let (mut zoom, mut overlay) = (editor.zoom, editor.overlay);
    let mut natural = use_signal(|| 0.0);
    // Обводка участка: где нажали и где указатель сейчас, в точках картинки.
    let mut outline = use_signal(|| None::<(Point, Point)>);
    let Some(source) = source() else {
        return rsx! {};
    };
    let title = t("Эталон", "Reference");
    let width = match zoom() {
        Some(zoom) if natural() > 0.0 => format!("{}px", natural() * zoom),
        _ => "100%".to_owned(),
    };
    let is_crisp = zoom().is_some_and(|zoom| zoom >= CRISP);
    let overlaid = overlay();
    let measure = move || async move {
        if let Ok(width) = document::eval(WIDTH).recv::<f64>().await {
            natural.set(width);
        }
    };
    let picking = (editor.crop)();
    let is_picking = picking.is_some();
    let mut finish = move || {
        if let Some((from, to)) = outline.take() {
            let (left, top) = (from.0.min(to.0), from.1.min(to.1));
            editor.take_crop([left, top, (from.0 - to.0).abs(), (from.1 - to.1).abs()]);
        }
    };
    let frame = outline().filter(|_| is_picking).map(|(from, to)| {
        let (left, top) = (from.0.min(to.0), from.1.min(to.1));
        let (width, height) = ((from.0 - to.0).abs(), (from.1 - to.1).abs());
        format!("left:{left}px;top:{top}px;width:{width}px;height:{height}px")
    });
    rsx! {
        section {
            class: "reference",
            class: if overlaid.is_some() { "folded" },
            role: "region",
            "aria-label": title,
            header {
                h2 { {title} }
                if let Some(crop) = picking {
                    CropHint { crop }
                }
                div { class: "choices",
                    Choice {
                        name: t("Вписать", "Fit"),
                        chosen: zoom().is_none(),
                        onclick: move |_| zoom.set(None),
                    }
                    for known in ZOOMS {
                        Choice {
                            key: "{known}",
                            name: "{known * 100.0} %",
                            chosen: zoom() == Some(known),
                            onclick: move |_| {
                                zoom.set(Some(known));
                                // О загрузке запомненного эталона страница могла не
                                // сообщить: она случилась раньше первого показа окна.
                                if natural() == 0.0 {
                                    spawn(measure());
                                }
                            },
                        }
                    }
                }
                div { class: "choices",
                    Choice {
                        name: t("Наложить на холст", "Lay over the canvas"),
                        chosen: overlaid.is_some(),
                        onclick: move |_| {
                            overlay.set(match overlaid {
                                Some(_) => None,
                                None => Some(Overlay::default()),
                            })
                        },
                    }
                    if let Some(shown) = overlaid {
                        Choice {
                            name: t("Двигать эталон", "Move the reference"),
                            chosen: shown.is_held,
                            onclick: move |_| {
                                overlay.set(Some(Overlay { is_held: !shown.is_held, ..shown }))
                            },
                        }
                        input {
                            r#type: "range",
                            "aria-label": t("Прозрачность эталона", "Reference opacity"),
                            min: "{FAINTEST}",
                            max: "1",
                            step: "0.05",
                            value: "{shown.opacity}",
                            oninput: move |event| {
                                if let Ok(opacity) = event.value().parse::<f64>() {
                                    overlay.set(Some(Overlay { opacity, ..shown }));
                                }
                            },
                        }
                    }
                }
                button { onclick: move |_| editor.show_snapshot(),
                    {t("Цвета со снимка…", "Colors from the screenshot…")}
                }
                button { onclick: move |_| ask_snapshot(editor), {t("Заменить…", "Replace…")} }
                IconButton {
                    drawing: icon::RESET,
                    name: t("Скрыть эталон", "Hide the reference"),
                    onclick: move |_| editor.hide_reference(),
                }
            }
            if overlaid.is_none() {
              div { class: "sheet",
                img {
                    class: if is_crisp { "crisp" },
                    class: if is_picking { "picking" },
                    draggable: false,
                    role: "img",
                    "aria-label": title,
                    src: "{source}",
                    style: "width:{width}",
                    onload: move |_| measure(),
                    onpointerdown: move |event| {
                        if is_picking {
                            let at = event.element_coordinates();
                            outline.set(Some(((at.x, at.y), (at.x, at.y))));
                        }
                    },
                    onpointermove: move |event| {
                        if let Some((from, _)) = outline() {
                            let at = event.element_coordinates();
                            outline.set(Some((from, (at.x, at.y))));
                        }
                    },
                    onpointerup: move |_| finish(),
                    onpointerleave: move |_| finish(),
                }
                if let Some(place) = frame {
                    div { class: "crop-box", style: place }
                }
              }
            }
        }
    }
}
