//! Готовая картинка REAPER, взятая из другой темы: рисуется как есть — в размере
//! своего масштаба, со всеми кадрами и теми же неподвижными краями.

use catalog::{Axis, Format};
use image::RgbaImage;
use image::imageops::{self, FilterType};
use project::{Drawing, Ready};
use theme_io::Margins;

use crate::KNOB_FRAMES;
use crate::brush::{ArtError, Brush};
use crate::sprite::{Sprite, join, layout, part};

/// Можно ли нарисовать картинку такого вида готовой. Прокрутка и клип устроены
/// у нас иначе, чем в файлах тем.
pub fn takes_ready(format: Format) -> bool {
    !matches!(format, Format::Scrollbar | Format::Item)
}

pub(crate) fn draw(
    brush: &Brush,
    format: Format,
    drawing: &Drawing,
    ready: Ready,
) -> Result<Sprite, ArtError> {
    let source = brush.pixels_of(&drawing.normal)?;
    let ratio = brush.factor / ready.scale;
    let cells = match format {
        Format::Knob => turns(&source),
        _ => {
            let (frames, axis) = layout(format);
            (0..frames)
                .map(|index| part(&source, index, frames, axis))
                .collect()
        }
    };
    let cells: Vec<RgbaImage> = cells.iter().map(|cell| scaled(cell, ratio)).collect();
    let edge = |edge: u32| match edge {
        0 => 0,
        edge => length(edge, ratio),
    };
    let [left, top, right, bottom] = ready.edges.map(edge);
    let margins = Margins {
        left,
        top,
        right,
        bottom,
    };
    Ok(Sprite::stretched(
        format,
        join(&cells, layout(format).1),
        margins,
    ))
}

/// Длина в пикселях нужного масштаба: меньше пикселя не бывает.
fn length(pixels: u32, ratio: f32) -> u32 {
    ((pixels as f32 * ratio).round() as u32).max(1)
}

/// Кадр в нужном масштабе. В своём масштабе он остаётся точка в точку.
fn scaled(cell: &RgbaImage, ratio: f32) -> RgbaImage {
    let (width, height) = (length(cell.width(), ratio), length(cell.height(), ratio));
    match (width, height) == cell.dimensions() {
        true => cell.clone(),
        false => imageops::resize(cell, width, height, FilterType::CatmullRom),
    }
}

/// Повороты ручки. В чужой ленте кадров сколько угодно, в ряд или друг под
/// другом; нам нужен кадр на каждое положение.
fn turns(strip: &RgbaImage) -> Vec<RgbaImage> {
    let (width, height) = strip.dimensions();
    let axis = match width > height {
        true => Axis::Horizontal,
        false => Axis::Vertical,
    };
    let side = width.min(height).max(1);
    let count = (width.max(height) / side).max(1);
    let last = (KNOB_FRAMES - 1) as f32;
    let nearest = |turn: u32| (turn as f32 / last * (count - 1) as f32).round() as u32;
    (0..KNOB_FRAMES)
        .map(|turn| part(strip, nearest(turn), count, axis))
        .collect()
}
