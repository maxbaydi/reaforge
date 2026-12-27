//! Готовая картинка и её запись в файлы.

use std::ops::Range;

use catalog::{Axis, Format};
use image::imageops::{self, FilterType};
use image::{GenericImage, GenericImageView, RgbaImage};
use theme_io::{Margins, with_end_extent, with_margins, with_side_extent, without_marks};

use crate::meter::BANDS as METER_BANDS;
use crate::{KNOB_FRAMES, scrollbar};

/// Кадры кнопки: обычный, под указателем, нажатый.
const STATES: u32 = 3;
/// Перегрузка: погасшая и горящая половины.
const CLIP_HALVES: u32 = 2;

/// Картинка темы без служебных линий.
#[derive(Clone, Debug, PartialEq)]
pub struct Sprite {
    pub format: Format,
    /// Все кадры одним изображением.
    pub image: RgbaImage,
    /// У растягиваемых картинок — неподвижные края, у движка — выступы тени.
    pub margins: Margins,
    /// Тень кнопки: рисуется поверх панели вокруг кнопки.
    pub overlay: Option<Overlay>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Overlay {
    pub image: RgbaImage,
    /// Насколько кадр накладки больше кадра кнопки с каждой стороны.
    pub extent: Margins,
}

impl Sprite {
    pub(crate) fn plain(format: Format, image: RgbaImage) -> Self {
        Self::stretched(format, image, Margins::default())
    }

    pub(crate) fn stretched(format: Format, image: RgbaImage, margins: Margins) -> Self {
        Self {
            format,
            image,
            margins,
            overlay: None,
        }
    }

    /// Число кадров: состояния кнопки, повороты ручки, полосы индикатора.
    pub fn frames(&self) -> u32 {
        layout(self.format).0
    }

    /// Один кадр в своём размере.
    pub fn cell(&self, index: u32) -> RgbaImage {
        let (frames, axis) = layout(self.format);
        part(&self.image, index, frames, axis)
    }

    /// Кадр в том виде, в каком REAPER поместит его в место этого размера.
    pub fn frame(&self, index: u32, width: u32, height: u32) -> RgbaImage {
        fit(&self.cell(index), self.margins, width, height)
    }

    /// Файлы картинки: окончание имени и изображение со служебными линиями.
    pub(crate) fn files(&self) -> Vec<(&'static str, RgbaImage)> {
        let mut image = self.image.clone();
        without_marks(&mut image);
        let Margins {
            left,
            top,
            right,
            bottom,
        } = self.margins;
        let image = match self.format {
            // У движка последняя строка служебная, даже если выступов нет.
            Format::Thumb(Axis::Horizontal) => with_side_extent(&image, left, right),
            Format::Thumb(Axis::Vertical) => with_end_extent(&image, top, bottom),
            Format::Scrollbar => scrollbar::with_marks(image),
            _ if self.margins == Margins::default() => image,
            _ => with_margins(&image, self.margins),
        };
        let overlay = self.overlay.as_ref().map(|overlay| {
            let mut image = overlay.image.clone();
            without_marks(&mut image);
            ("_ol", with_margins(&image, overlay.extent))
        });
        std::iter::once(("", image)).chain(overlay).collect()
    }
}

impl Overlay {
    /// Тень одного кадра в своём размере.
    pub fn cell(&self, index: u32) -> RgbaImage {
        part(&self.image, index, STATES, Axis::Horizontal)
    }
}

/// Кадр с этим номером из изображения с несколькими кадрами.
/// Сколько кадров в картинке такого вида и вдоль какой стороны они лежат.
pub(crate) fn layout(format: Format) -> (u32, Axis) {
    let frames = match format {
        Format::Button | Format::Row => STATES,
        Format::Knob => KNOB_FRAMES,
        Format::Strip(_) => METER_BANDS,
        Format::Clip(_) => CLIP_HALVES,
        Format::Groove(_)
        | Format::Thumb(_)
        | Format::Backdrop
        | Format::Item
        | Format::Well
        | Format::Overlay
        | Format::Scrollbar => 1,
    };
    let axis = match format {
        Format::Button | Format::Strip(Axis::Vertical) | Format::Clip(Axis::Horizontal) => {
            Axis::Horizontal
        }
        _ => Axis::Vertical,
    };
    (frames, axis)
}

pub(crate) fn part(image: &RgbaImage, index: u32, count: u32, axis: Axis) -> RgbaImage {
    let (width, height) = image.dimensions();
    let index = index.min(count - 1);
    let view = match axis {
        Axis::Horizontal => image.view(width / count * index, 0, width / count, height),
        Axis::Vertical => image.view(0, height / count * index, width, height / count),
    };
    view.to_image()
}

/// Отрезок исходной стороны и отрезок, на который он ложится.
type Span = (Range<u32>, Range<u32>);

/// Делит сторону на начало, растяжимую середину и конец.
fn spans(from: u32, to: u32, start: u32, end: u32) -> Vec<Span> {
    if from == to || start + end >= from.min(to) {
        return vec![(0..from, 0..to)];
    }
    vec![
        (0..start, 0..start),
        (start..from - end, start..to - end),
        (from - end..from, to - end..to),
    ]
}

/// Растягивает рисунок, сохраняя его края.
fn fit(image: &RgbaImage, margins: Margins, width: u32, height: u32) -> RgbaImage {
    if image.dimensions() == (width, height) {
        return image.clone();
    }
    let columns = spans(image.width(), width, margins.left, margins.right);
    let rows = spans(image.height(), height, margins.top, margins.bottom);
    let mut fitted = RgbaImage::new(width, height);
    for (from_y, to_y) in &rows {
        for (from_x, to_x) in columns.iter().filter(|(from, _)| !from.is_empty()) {
            if from_y.is_empty() {
                continue;
            }
            let piece = image.view(
                from_x.start,
                from_y.start,
                from_x.len() as u32,
                from_y.len() as u32,
            );
            let (w, h) = (to_x.len() as u32, to_y.len() as u32);
            let piece = imageops::resize(&piece.to_image(), w, h, FilterType::Triangle);
            fitted
                .copy_from(&piece, to_x.start, to_y.start)
                .expect("часть лежит внутри рисунка");
        }
    }
    fitted
}

/// Складывает одинаковые кадры в одно изображение.
pub(crate) fn join(frames: &[RgbaImage], axis: Axis) -> RgbaImage {
    let (width, height) = frames.first().map_or((0, 0), RgbaImage::dimensions);
    let count = frames.len() as u32;
    let mut joined = match axis {
        Axis::Horizontal => RgbaImage::new(width * count, height),
        Axis::Vertical => RgbaImage::new(width, height * count),
    };
    for (index, frame) in (0..).zip(frames) {
        let (x, y) = match axis {
            Axis::Horizontal => (index * width, 0),
            Axis::Vertical => (0, index * height),
        };
        joined
            .copy_from(frame, x, y)
            .expect("кадры одного размера помещаются");
    }
    joined
}
