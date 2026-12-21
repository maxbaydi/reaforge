//! Ручка: лента кадров от крайнего левого положения до крайнего правого.

use catalog::{Axis, Format};
use image::RgbaImage;
use project::KnobSkin;

use crate::brush::{ArtError, Brush};
use crate::paint::{Rgba, darken, document, gradient, lighten, stroke};
use crate::raster::{canvas, pixels, render};
use crate::sprite::{Sprite, join};

/// Нечётное число: средний кадр точно посередине.
pub const FRAMES: u32 = 61;

/// Поворот ручки в каждую сторону от середины, градусы.
const SWING: f32 = 135.0;
const SHADE: f32 = 0.4;
/// Промежуток между дугой и ручкой.
const ARC_GAP: f32 = 1.0;
/// Начало и конец указателя от центра, в долях радиуса ручки.
const POINTER: (f32, f32) = (0.35, 0.82);

/// `from_center` — дуга растёт от середины, как у панорамы.
pub(crate) fn draw(brush: &Brush, from_center: bool) -> Result<Sprite, ArtError> {
    let image = match &brush.picture.file {
        Some(drawing) => {
            let base = brush.open(&drawing.normal)?;
            let pointer = drawing.pointer.as_deref();
            let pointer = pointer.map(|file| brush.open(file)).transpose()?;
            let side = side(brush);
            let frame = |angle: f32| {
                let mut canvas = canvas(side, side);
                match &pointer {
                    Some(pointer) => {
                        base.draw(&mut canvas, 0.0);
                        pointer.draw(&mut canvas, angle);
                    }
                    // Без отдельного указателя поворачивается весь рисунок.
                    None => base.draw(&mut canvas, angle),
                }
                pixels(&canvas)
            };
            let frames: Vec<RgbaImage> = angles().map(frame).collect();
            join(&frames, Axis::Vertical)
        }
        None => stack(brush, from_center),
    };
    Ok(Sprite::plain(Format::Knob, image))
}

fn side(brush: &Brush) -> u32 {
    brush.width.min(brush.height)
}

fn angles() -> impl Iterator<Item = f32> {
    let step = SWING * 2.0 / (FRAMES - 1) as f32;
    (0..FRAMES).map(move |frame| frame as f32 * step - SWING)
}

fn stack(brush: &Brush, from_center: bool) -> RgbaImage {
    let skin: KnobSkin = brush.skin();
    let side = side(brush) as f32;
    let center = side / 2.0;
    let arc = brush.line(skin.arc);
    let arc_radius = center - arc / 2.0;
    let gap = if arc > 0.0 { brush.line(ARC_GAP) } else { 0.0 };
    let radius = (center - arc - gap).max(1.0);
    let border = brush.line(1.0);
    let body = brush.color(brush.picture.face.unwrap_or(skin.body));
    let pointer = brush.color(brush.picture.ink.unwrap_or(skin.pointer));
    let shade = skin.relief * SHADE;

    let mut content = gradient(
        "body",
        (0.0, 1.0),
        &[(0.0, lighten(body, shade)), (1.0, darken(body, shade))],
    );
    let track = curve(
        center,
        arc_radius,
        (-SWING, SWING),
        brush.color(skin.unlit),
        arc,
    );
    let edge = stroke(brush.color(skin.border), border);
    let lit = brush.color(skin.lit);
    let start = if from_center { 0.0 } else { -SWING };
    let line = brush.line(skin.pointer_width);
    for (frame, angle) in angles().enumerate() {
        let y = frame as f32 * side;
        let (low, high) = (start.min(angle), start.max(angle));
        let lit = curve(center, arc_radius, (low, high), lit, arc);
        let (inner, outer) = (center - radius * POINTER.0, center - radius * POINTER.1);
        content.push_str(&format!(
            "<g transform=\"translate(0 {y})\">{track}{lit}\
             <circle cx=\"{center}\" cy=\"{center}\" r=\"{radius}\" fill=\"url(#body)\"/>\
             <circle cx=\"{center}\" cy=\"{center}\" r=\"{}\" {edge}/>\
             <path d=\"M{center} {inner}V{outer}\" transform=\"rotate({angle} {center} {center})\" \
             {} stroke-linecap=\"round\"/></g>",
            radius - border / 2.0,
            stroke(pointer, line),
        ));
    }
    render(&document(side, side * FRAMES as f32, &content))
}

/// Часть окружности между двумя углами; ноль — вверху.
fn curve(center: f32, radius: f32, (from, to): (f32, f32), color: Rgba, width: f32) -> String {
    if width <= 0.0 || to <= from {
        return String::new();
    }
    let point = |angle: f32| {
        let (sin, cos) = angle.to_radians().sin_cos();
        (center + radius * sin, center - radius * cos)
    };
    let ((x1, y1), (x2, y2)) = (point(from), point(to));
    let large = u8::from(to - from > 180.0);
    format!(
        "<path d=\"M{x1} {y1}A{radius} {radius} 0 {large} 1 {x2} {y2}\" {}/>",
        stroke(color, width)
    )
}
