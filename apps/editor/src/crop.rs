//! «Взять с эталона»: участок снимка программы-образца становится рисунком
//! элемента. Его обводят мышью прямо на эталоне.

use art::Slot;
use base64::prelude::{BASE64_STANDARD, Engine};
use catalog::Format;
use dioxus::prelude::*;
use project::File;

use crate::editor::{Editor, editor};
use crate::fields::Choice;
use crate::signs;
use crate::text::t;

/// Участок короче этого с любой стороны — щелчок, а не обводка. В точках окна.
const SMALLEST: f64 = 3.0;

/// Вырезает участок эталона: получает его место на картинке в точках окна,
/// присылает PNG в своих точках снимка.
const CUT: &str = r#"
const [x, y, width, height] = await dioxus.recv();
const image = document.querySelector(".reference img");
const scale = image.naturalWidth / image.getBoundingClientRect().width;
const size = (length) => Math.max(1, Math.round(length * scale));
const canvas = new OffscreenCanvas(size(width), size(height));
const pen = canvas.getContext("2d");
pen.drawImage(image, Math.round(x * scale), Math.round(y * scale), canvas.width, canvas.height, 0, 0, canvas.width, canvas.height);
const bytes = new Uint8Array(await (await canvas.convertToBlob({ type: "image/png" })).arrayBuffer());
let text = "";
for (const byte of bytes) text += String.fromCharCode(byte);
dioxus.send(btoa(text));
"#;

/// Что обводят на эталоне: элемент и его части.
#[derive(Clone, Debug, PartialEq)]
pub struct Crop {
    /// Название элемента для подсказки.
    pub title: String,
    pub parts: Vec<Part>,
    /// Часть, которой достанется следующая обводка.
    pub chosen: usize,
}

/// Часть элемента со своим рисунком: состояние кнопки, жёлоб или движок.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub name: String,
    pub images: Vec<String>,
}

/// Можно ли нарисовать картинку такого вида куском снимка. Индикатору нужны
/// полосы, прокрутке — карта, клип красит REAPER: кусок снимка ими не станет.
fn takes_crop(format: Format) -> bool {
    !matches!(
        format,
        Format::Strip(_) | Format::Clip(_) | Format::Scrollbar | Format::Item
    )
}

/// Части элемента по состояниям его картинок.
pub fn parts<'a>(slots: impl Iterator<Item = &'a Slot>) -> Vec<Part> {
    let mut parts: Vec<Part> = Vec::new();
    for slot in slots.filter(|slot| takes_crop(slot.format)) {
        let name = signs::state(slot.state);
        match parts.iter_mut().find(|part| part.name == name) {
            Some(part) => part.images.push(slot.image.clone()),
            None => parts.push(Part {
                name: name.to_owned(),
                images: vec![slot.image.clone()],
            }),
        }
    }
    parts
}

impl Editor {
    /// Есть ли с чего брать.
    pub fn can_crop(self) -> bool {
        self.snapshot.read().is_some()
    }

    /// Ждёт, пока на эталоне обведут участок для одной из этих частей. Эталон
    /// встаёт над холстом, даже если был спрятан или наложен на него.
    pub fn ask_crop(mut self, title: String, parts: Vec<Part>, chosen: usize) {
        if parts.is_empty() || !self.can_crop() {
            return;
        }
        self.overlay.set(None);
        self.reference.set(true);
        self.crop.set(Some(Crop {
            title,
            parts,
            chosen,
        }));
    }

    pub fn stop_crop(mut self) {
        self.crop.set(None);
    }

    /// Рисует выбранную часть обведённым участком: его место на эталоне — в
    /// точках окна. У элемента из одной части на этом всё и кончается.
    pub fn take_crop(self, [x, y, width, height]: [f64; 4]) {
        let crop = self.crop.peek().clone();
        let part =
            crop.and_then(|crop| Some((crop.parts.get(crop.chosen)?.clone(), crop.parts.len())));
        let Some((part, count)) = part else {
            return;
        };
        if width < SMALLEST || height < SMALLEST {
            return;
        }
        spawn(async move {
            let mut cut = document::eval(CUT);
            if cut.send([x, y, width, height]).is_err() {
                return;
            }
            let picture = cut.recv::<String>().await.ok();
            let picture = picture.and_then(|text| BASE64_STANDARD.decode(text).ok());
            let (Some(picture), Some(image)) = (picture, part.images.first()) else {
                return;
            };
            let name = format!("{} {image}.png", t("с эталона", "from reference"));
            self.change_drawing(&part.images, &name, File::new(picture));
            if count == 1 {
                self.stop_crop();
            }
        });
    }
}

/// Подсказка в заголовке эталона, пока на нём ждут обводки.
#[component]
pub fn CropHint(crop: Crop) -> Element {
    let editor = editor();
    let mut state = editor.crop;
    let Crop {
        title,
        parts,
        chosen,
    } = crop;
    let hint = t("Обведите на эталоне", "Outline on the reference");
    rsx! {
        div { class: "crop-hint",
            p { role: "status", "{hint}: {title}" }
            if parts.len() > 1 {
                div { class: "choices parts",
                    for (at , part) in parts.iter().enumerate() {
                        Choice {
                            key: "{part.name}",
                            name: part.name.clone(),
                            chosen: at == chosen,
                            onclick: move |_| {
                                if let Some(crop) = state.write().as_mut() {
                                    crop.chosen = at;
                                }
                            },
                        }
                    }
                }
            }
            button { class: "primary", onclick: move |_| editor.stop_crop(),
                {t("Готово", "Done")}
            }
        }
    }
}
