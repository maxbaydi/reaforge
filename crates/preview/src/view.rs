//! Отрисовка панели.

use std::collections::BTreeSet;

use catalog::{Axis, Flag, Format, Image, Kind, Panel};
use dioxus::prelude::*;
use project::Scale;
use theme_io::Font;

use crate::digits::{self, Mark};
use crate::gallery::{Shot, position};
use crate::sample::Who;
use crate::{Gallery, Piece, Rgba, Rows, sample, status};

/// Стили предпросмотра: окно подключает их один раз. Картинки темы — отдельно,
/// в [`Gallery::style`].
pub const STYLE: &str = include_str!("view.css");

/// Погасшая доля индикатора в примере: левый и правый каналы.
const QUIET: [f32; 2] = [34.0, 41.0];
/// Полоска перегрузки у края индикатора, в пикселях.
const CLIP_LENGTH: f32 = 6.0;
/// До какой длины растянут образец картинки без своего размера.
const STRETCHED: f32 = 28.0;

/// Панель темы в пикселях экрана выбранного масштаба.
#[component]
pub fn PanelView(
    panel: Panel,
    scale: Scale,
    /// Размер панели в пикселях при 100 %.
    width: f32,
    height: f32,
    pieces: Vec<Piece>,
    fonts: Vec<Font>,
    gallery: Gallery,
    /// Состояния трека: от них зависят фон панели и индикаторы.
    #[props(default)]
    flags: BTreeSet<Flag>,
    #[props(default)] who: Who,
) -> Element {
    let armed = flags.contains(&Flag::Armed);
    let frame = gallery.shot(Gallery::frame(panel, &flags));
    let frame = frame.map(|shot| shot.class.clone()).unwrap_or_default();
    let factor = scale.factor();
    let (width, height) = (width * factor, height * factor);
    rsx! {
        div { class: "rf-panel", style: "width:{width}px;height:{height}px",
            div { class: "rf-frame rf-image {frame}" }
            for piece in pieces {
                PieceView {
                    key: "{piece.id}",
                    panel,
                    factor,
                    piece: piece.clone(),
                    fonts: fonts.clone(),
                    gallery: gallery.clone(),
                    armed,
                    who,
                }
            }
        }
    }
}

/// Одна картинка темы. Пока показа с этой картинкой нет, места не занимает.
#[component]
pub fn Thumb(image: String, gallery: Gallery) -> Element {
    let Some(shot) = gallery.shot(&image) else {
        return rsx! {};
    };
    let kind = match shot.format {
        Format::Button => "rf-states",
        Format::Strip(_) => "rf-strip",
        _ => "",
    };
    // Картинка, которую REAPER растягивает, в своём размере почти не видна.
    let (width, height) = match shot.format {
        Format::Groove(Axis::Horizontal) | Format::Row => (STRETCHED, shot.height),
        Format::Groove(Axis::Vertical) => (shot.width, STRETCHED),
        Format::Backdrop | Format::Item | Format::Well => (STRETCHED, STRETCHED / 2.0),
        _ => (shot.width, shot.height),
    };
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
pub fn ScrollBar(gallery: Gallery, vertical: bool) -> Element {
    let Some(shot) = gallery.shot(catalog::SCROLLBAR) else {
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

#[component]
fn PieceView(
    panel: Panel,
    factor: f32,
    piece: Piece,
    fonts: Vec<Font>,
    gallery: Gallery,
    armed: bool,
    who: Who,
) -> Element {
    let area = piece.area;
    let size = (area.right - area.left, area.bottom - area.top);
    let mut style = format!(
        "left:{}px;top:{}px;width:{}px;height:{}px",
        area.left, area.top, size.0, size.1
    );
    if let Some(fill) = piece.fill {
        style.push_str(&format!(";background-color:{}", css(fill)));
    }
    if let Some(ink) = piece.ink {
        style.push_str(&format!(";color:{}", css(ink)));
    }
    let parts = Parts {
        panel,
        piece: &piece,
        gallery: &gallery,
        size,
    };
    let picture = piece.image.as_deref().and_then(|image| gallery.shot(image));
    let (class, content) = match piece.kind {
        Kind::Button if piece.caption.is_none() => ("rf-button", rsx! {}),
        Kind::Fader if piece.is_knob => ("rf-knob", parts.knob()),
        Kind::Fader => ("rf-fader", parts.fader()),
        Kind::TrackMeter | Kind::MasterMeter | Kind::MasterMixerMeter => {
            ("rf-meter", parts.meter(armed))
        }
        Kind::List | Kind::ParameterList => {
            style.push_str(&face_style(&piece, &fonts));
            ("rf-list", parts.rows(factor))
        }
        Kind::StatusText => {
            let size = status::time_size(size.0, size.1);
            let face = fonts
                .first()
                .map(|font| font.face.replace(['\'', ';', '\\'], ""));
            let face = face.unwrap_or_default();
            style.push_str(&format!(";font:700 {size}px '{face}', sans-serif"));
            (
                "rf-status",
                rsx! {
                    b { {sample::text(panel, &piece.id, who)} }
                    span { style: "font-size:{size * status::STATE_SHARE}px", {sample::STATE} }
                },
            )
        }
        Kind::Area if !piece.lists.is_empty() => ("rf-area rf-lists", parts.lists(factor, &fonts)),
        Kind::Area => (
            "rf-area",
            rsx! {
                span { {sample::area(&piece.id)} }
            },
        ),
        _ => {
            style.push_str(&text_style(&piece, &fonts, factor));
            let text = match &piece.caption {
                Some(caption) => caption.clone(),
                None => sample::text(panel, &piece.id, who).to_owned(),
            };
            (
                "rf-text",
                rsx! {
                    span { {text} }
                },
            )
        }
    };
    let picture = picture.map_or_else(String::new, |shot| {
        let states = match shot.format {
            Format::Button => "rf-states",
            _ => "",
        };
        format!("rf-image {states} {}", shot.class)
    });
    rsx! {
        div {
            class: "rf-piece {class} {picture}",
            "data-id": "{piece.id}",
            "data-image": piece.image.clone(),
            style,
            {content}
        }
    }
}

/// Элемент, который REAPER складывает из нескольких картинок.
struct Parts<'a> {
    panel: Panel,
    piece: &'a Piece,
    gallery: &'a Gallery,
    size: (f32, f32),
}

impl Parts<'_> {
    fn images(&self) -> &'static [Image] {
        catalog::element(self.panel, &self.piece.id).map_or(&[], |known| known.images)
    }

    /// Картинка части элемента: `track`, `thumb`, `strip`.
    fn shot(&self, part: &str) -> Option<&Shot> {
        let image = self.images().iter().find(|image| image.state == part)?;
        self.gallery.shot(image.name)
    }

    fn is_vertical(&self) -> bool {
        self.size.1 > self.size.0
    }

    /// То же с учётом того, вытянут ли элемент вверх.
    fn turned(&self, part: &str) -> Option<&Shot> {
        match self.is_vertical() {
            true => self.shot(&format!("{part}-vertical")),
            false => self.shot(part),
        }
    }

    fn knob(&self) -> Element {
        let class = self.shot("knob").map(|shot| shot.class.as_str());
        rsx! {
            div { class: "rf-fill {class.unwrap_or_default()}" }
        }
    }

    fn fader(&self) -> Element {
        let groove = self.turned("track").map(|shot| shot.class.as_str());
        let thumb = self.turned("thumb").map(|shot| {
            let edge = shot.margins;
            let (left, top) = (edge.left as f32, edge.top as f32);
            // Тень выступает за движок и на ход не влияет.
            let body = (
                shot.width - left - edge.right as f32,
                shot.height - top - edge.bottom as f32,
            );
            let position = position(&self.piece.id);
            let (x, y) = match self.is_vertical() {
                true => (
                    (self.size.0 - shot.width) / 2.0,
                    (self.size.1 - body.1) * (1.0 - position) - top,
                ),
                false => (
                    (self.size.0 - body.0) * position - left,
                    (self.size.1 - shot.height) / 2.0,
                ),
            };
            let place = format!(
                "left:{}px;top:{}px;width:{}px;height:{}px",
                x.floor(),
                y.floor(),
                shot.width,
                shot.height
            );
            (shot.class.as_str(), place)
        });
        rsx! {
            div { class: "rf-groove rf-image {groove.unwrap_or_default()}" }
            if let Some((class, place)) = thumb {
                div { class: "rf-thumb {class}", style: place }
            }
        }
    }

    fn meter(&self, armed: bool) -> Element {
        let class = |shot: Option<&Shot>| shot.map_or("", |shot| shot.class.as_str()).to_owned();
        let clip = class(self.turned("clip"));
        let strip = class(self.turned("strip"));
        let direction = if self.is_vertical() {
            "along"
        } else {
            "across"
        };
        let armed = if armed { "armed" } else { "" };
        let is_master = self.piece.kind == Kind::MasterMixerMeter;
        let numbers = self.piece.scale.map(|inks| {
            let height = self.size.1 - if is_master { digits::RMS_ROW } else { 0.0 };
            let marks = digits::marks(is_master, height).into_iter();
            let style = |mark: &Mark| {
                let ink = css(digits::ink(inks, mark.share));
                format!("top:{}px;color:{ink}", mark.middle)
            };
            marks.map(|mark| (style(&mark), mark)).collect::<Vec<_>>()
        });
        rsx! {
            div { class: "rf-levels {direction} {armed}", style: "--clip:{CLIP_LENGTH}px",
                div { class: "rf-clip {clip}" }
                for (channel , quiet) in QUIET.into_iter().enumerate() {
                    div {
                        key: "{channel}",
                        class: "rf-channel {strip}",
                        style: "--quiet:{quiet}%",
                    }
                }
            }
            if let Some(numbers) = numbers {
                div { class: "rf-scale", "data-master": "{is_master}",
                    b { {sample::PEAK} }
                    for (style , mark) in numbers {
                        i {
                            // Цифры повторяются: «6» есть и над нулём, и под ним.
                            key: "{mark.column:?}{mark.middle}",
                            class: mark.column.class(),
                            style,
                            {mark.text}
                        }
                    }
                    if is_master {
                        u { {sample::RMS} }
                    }
                }
            }
        }
    }

    /// Список эффектов, посылов или параметров с примерами строк.
    fn rows(&self, factor: f32) -> Element {
        let height = self.piece.row.unwrap_or(sample::ROW_HEIGHT * factor);
        let count = (self.size.1 / height).floor() as usize;
        self.rows_of(&self.piece.id, height, count, usize::MAX)
    }

    /// Эффекты и посылы внутри области: REAPER делит её между ними сам. Занятых
    /// строк в каждом списке по одной-две, остальные пусты.
    fn lists(&self, factor: f32, fonts: &[Font]) -> Element {
        let shown = self
            .piece
            .lists
            .iter()
            .filter(|list| !sample::rows(list.id).is_empty());
        let shown: Vec<&Rows> = shown.take(sample::INNER_LISTS).collect();
        let mut room = self.size.1;
        let blocks = shown.iter().enumerate().map(|(index, list)| {
            let height = list.row.unwrap_or(sample::ROW_HEIGHT * factor);
            // Последний список забирает всё, что осталось.
            let lists_left = (shown.len() - index) as f32;
            let count = (room / lists_left / height)
                .ceil()
                .min((room / height).floor());
            room -= count * height;
            let face = list.font.and_then(|number| fonts.get(number - 1));
            let face = face.map(|font| font.face.replace(['\'', ';', '\\'], ""));
            let style = face.map_or_else(String::new, |face| {
                format!("font-family:'{face}', sans-serif")
            });
            let used = sample::USED_ROWS[index.min(sample::USED_ROWS.len() - 1)];
            (
                list.id,
                style,
                self.rows_of(list.id, height, count as usize, used),
            )
        });
        let blocks: Vec<_> = blocks.collect();
        rsx! {
            for (id , style , rows) in blocks {
                div { key: "{id}", class: "rf-list", "data-list": id, style, {rows} }
            }
        }
    }

    /// Строки списка `id`: первые `used` заняты примерами, остальные пусты.
    fn rows_of(&self, id: &str, height: f32, count: usize, used: usize) -> Element {
        let images = catalog::element(self.panel, id).map_or(&[][..], |known| known.images);
        let shot = |state: &str| {
            let image = images.iter().find(|image| image.state == state)?;
            self.gallery.shot(image.name)
        };
        let samples = sample::rows(id);
        let rows = (0..count).map(|index| {
            let sample = samples.get(index).filter(|_| index < used).copied();
            let (state, text) = sample.unwrap_or(("empty", ""));
            let class = shot(state).map(|shot| shot.class.clone());
            (index, class.unwrap_or_default(), text)
        });
        let size = height * sample::ROW_TEXT;
        rsx! {
            for (index , class , text) in rows {
                div {
                    key: "{index}",
                    class: "rf-row rf-image rf-states {class}",
                    style: "height:{height}px;font-size:{size}px",
                    "{text}"
                }
            }
        }
    }
}

fn css([red, green, blue, alpha]: Rgba) -> String {
    format!("rgb({red} {green} {blue} / {})", f32::from(alpha) / 255.0)
}

/// Шрифт элемента и его имя для стиля. Имя — свободный текст: кавычки не должны
/// закрыть строку.
fn font<'a>(piece: &Piece, fonts: &'a [Font]) -> Option<(&'a Font, String)> {
    let font = fonts.get(piece.text.font?.checked_sub(1)?)?;
    Some((font, font.face.replace(['\'', ';', '\\'], "")))
}

/// Строки списка набраны шрифтом элемента, а их размер задаёт высота строки.
fn face_style(piece: &Piece, fonts: &[Font]) -> String {
    let face = font(piece, fonts).map(|(_, face)| face);
    face.map_or_else(String::new, |face| {
        format!(";font-family:'{face}', sans-serif")
    })
}

fn text_style(piece: &Piece, fonts: &[Font], factor: f32) -> String {
    let text = &piece.text;
    let [left, top, right, bottom] = text.margins;
    let justify = match text.align {
        align if align < 0.25 => "flex-start",
        align if align > 0.75 => "flex-end",
        _ => "center",
    };
    let lines = match justify {
        "flex-start" => "left",
        "flex-end" => "right",
        _ => "center",
    };
    let mut style = format!(
        ";padding:{top}px {right}px {bottom}px {left}px;justify-content:{justify};text-align:{lines}"
    );
    if let Some((font, face)) = font(piece, fonts) {
        let slant = if font.italic { "italic" } else { "normal" };
        let size = f32::from(font.size) * factor;
        style.push_str(&format!(
            ";font:{slant} {} {size}px '{face}', sans-serif",
            font.weight
        ));
    }
    style
}
