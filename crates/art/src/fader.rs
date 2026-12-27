//! Фейдер: жёлоб и движок.

use catalog::{Axis, Format};
use image::RgbaImage;
use project::FaderSkin;
use theme_io::Margins;

use crate::brush::{ArtError, Brush};
use crate::paint::{BLACK, darken, document, fade, fill, gradient, lighten, stroke};
use crate::raster::render;
use crate::sprite::Sprite;

const SHADE: f32 = 0.45;
const SHADOW_OPACITY: f32 = 0.5;
/// Сколько пикселей середины жёлоба растягивается.
const STRETCHED: f32 = 2.0;
/// Пустой выступ движка со стороны, противоположной заливке.
const OPPOSITE: f32 = 2.0;
/// Расстояние от края фейдера до начала жёлоба.
const GROOVE_INSET: f32 = 2.0;

/// Прямоугольник, заданный вдоль и поперёк хода фейдера.
struct Bar {
    axis: Axis,
    along: f32,
    across: f32,
    length: f32,
    width: f32,
}

impl Bar {
    fn svg(&self, radius: f32, paint: &str) -> String {
        let (x, y, w, h) = match self.axis {
            Axis::Horizontal => (self.along, self.across, self.length, self.width),
            Axis::Vertical => (self.across, self.along, self.width, self.length),
        };
        format!("<rect x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" rx=\"{radius}\" {paint}/>")
    }

    fn inward(&self, step: f32) -> Self {
        Self {
            along: self.along + step,
            across: self.across + step,
            length: self.length - step * 2.0,
            width: self.width - step * 2.0,
            axis: self.axis,
        }
    }
}

fn image(axis: Axis, length: f32, width: f32, content: &str) -> RgbaImage {
    let (w, h) = match axis {
        Axis::Horizontal => (length, width),
        Axis::Vertical => (width, length),
    };
    render(&document(w, h, content))
}

/// Ширина фейдера поперёк хода.
fn width(brush: &Brush, axis: Axis) -> f32 {
    match axis {
        Axis::Horizontal => brush.height as f32,
        Axis::Vertical => brush.width as f32,
    }
}

/// Свой рисунок, у которого поперечный размер задан, а длина — по пропорции.
fn own(brush: &Brush, axis: Axis, width: f32) -> Result<Option<RgbaImage>, ArtError> {
    let Some(drawing) = &brush.picture.file else {
        return Ok(None);
    };
    let artwork = brush.open(&drawing.normal)?;
    let (w, h) = artwork.size();
    let size = |length: f32| (length.round() as u32).max(1);
    Ok(Some(match axis {
        Axis::Horizontal => artwork.image(size(w * width / h), size(width)),
        Axis::Vertical => artwork.image(size(width), size(h * width / w)),
    }))
}

/// Края картинки вдоль хода: растягивается только то, что между ними.
fn ends(axis: Axis, end: u32) -> Margins {
    match axis {
        Axis::Horizontal => Margins {
            left: end,
            right: end,
            top: 1,
            bottom: 1,
        },
        Axis::Vertical => Margins {
            left: 1,
            right: 1,
            top: end,
            bottom: end,
        },
    }
}

pub(crate) fn groove(brush: &Brush, axis: Axis) -> Result<Sprite, ArtError> {
    let format = Format::Groove(axis);
    let width = width(brush, axis);
    if let Some(image) = own(brush, axis, width)? {
        let length = match axis {
            Axis::Horizontal => image.width(),
            Axis::Vertical => image.height(),
        };
        let is_whole = brush.picture.file.as_ref().is_some_and(|file| file.whole);
        let margins = match is_whole {
            true => Margins::default(),
            false => ends(axis, (length.saturating_sub(1) / 2).max(1)),
        };
        return Ok(Sprite::stretched(format, image, margins));
    }
    let skin: FaderSkin = brush.skin();
    let thickness = brush.line(skin.groove_width).min(width);
    // Тонкий жёлоб скруглён до конца, широкий — поле с углами вида. Под
    // заливкой он идёт во весь фейдер: заливка начинается у самого его края.
    let radius = (skin.radius * brush.factor).min(thickness / 2.0);
    let inset = match skin.filled {
        true => 0.0,
        false => brush.pixels(GROOVE_INSET),
    };
    let end = inset + radius.ceil();
    let length = end * 2.0 + STRETCHED;
    let bar = Bar {
        axis,
        along: inset,
        across: ((width - thickness) / 2.0).floor(),
        length: length - inset * 2.0,
        width: thickness,
    };
    let color = brush.color(brush.picture.face.unwrap_or(skin.groove));
    let mut content = bar.svg(radius, &fill(color));
    if skin.relief > 0.0 && thickness > 2.0 {
        // Углубление: верхний край темнее самого жёлоба.
        let line = brush.line(1.0);
        let edge = fade(BLACK, skin.relief * SHADE);
        let edge = stroke(edge, line);
        content.push_str(&bar.inward(line / 2.0).svg(radius, &edge));
    }
    let image = image(axis, length, width, &content);
    Ok(Sprite::stretched(format, image, ends(axis, end as u32)))
}

/// Свой рисунок движка с заливкой: `(длина, толщина)` полосы. Полоса лежит под
/// рисунком и доходит до его середины, поэтому у рисунка со скруглёнными
/// углами просветов нет.
fn trailed(
    brush: &Brush,
    axis: Axis,
    skin: &FaderSkin,
    body: &RgbaImage,
    (tail, thickness): (f32, f32),
) -> Sprite {
    let (along, across) = match axis {
        Axis::Horizontal => (body.width() as f32, body.height() as f32),
        Axis::Vertical => (body.height() as f32, body.width() as f32),
    };
    let (before, after) = match axis {
        Axis::Horizontal => (tail, OPPOSITE),
        Axis::Vertical => (OPPOSITE, tail),
    };
    let half = (along / 2.0).floor();
    let (start, length) = match axis {
        Axis::Horizontal => (0.0, before + half),
        Axis::Vertical => (before + half, along - half + after),
    };
    let trail = Bar {
        axis,
        along: start,
        across: ((across - thickness) / 2.0).floor(),
        length,
        width: thickness,
    };
    let content = trail.svg(0.0, &fill(brush.color(skin.fill)));
    let mut image = image(axis, before + along + after, across, &content);
    let (x, y) = match axis {
        Axis::Horizontal => (before as i64, 0),
        Axis::Vertical => (0, before as i64),
    };
    image::imageops::overlay(&mut image, body, x, y);
    Sprite::stretched(
        Format::Thumb(axis),
        image,
        tail_margins(axis, before, after),
    )
}

/// Выступы движка вдоль хода.
fn tail_margins(axis: Axis, before: f32, after: f32) -> Margins {
    match axis {
        Axis::Horizontal => Margins {
            left: before as u32,
            right: after as u32,
            ..Margins::default()
        },
        Axis::Vertical => Margins {
            top: before as u32,
            bottom: after as u32,
            ..Margins::default()
        },
    }
}

/// Движок. `reach` — длина заливки, которую вид может протянуть за ним к началу
/// хода: REAPER рисует выступ движка целиком и нигде его не обрезает.
pub(crate) fn thumb(brush: &Brush, axis: Axis, reach: u32) -> Result<Sprite, ArtError> {
    let format = Format::Thumb(axis);
    let skin: FaderSkin = brush.skin();
    let across = (width(brush, axis) * skin.thumb_size).round().max(1.0);
    let tail = if skin.filled { reach as f32 } else { 0.0 };
    // Толщина заливки: своя или с движок, но не шире его.
    let thickness = match skin.fill_width > 0.0 {
        true => (width(brush, axis) * skin.fill_width)
            .round()
            .clamp(1.0, across),
        false => across,
    };
    if let Some(image) = own(brush, axis, across)? {
        return Ok(match tail > 0.0 {
            true => trailed(brush, axis, &skin, &image, (tail, thickness)),
            false => Sprite::plain(format, image),
        });
    }
    let along = (across * skin.thumb_aspect).round().max(1.0);
    let shadow = skin.shadow * brush.factor;
    // Тень одинаково выступает со всех сторон: движок остаётся посередине.
    let extent = (shadow * 1.5).ceil();
    // Заливка лежит со стороны начала хода: слева, а у вертикального — снизу.
    // Выступ с другой стороны не бывает пустым: метку с одной стороны REAPER не
    // понимает, а одинокую в углу можно принять за боковую линию.
    let far = extent + tail;
    let near = if tail > 0.0 {
        extent.max(OPPOSITE)
    } else {
        extent
    };
    let (before, after) = match axis {
        Axis::Horizontal => (far, near),
        Axis::Vertical => (near, far),
    };
    let bar = Bar {
        axis,
        along: before,
        across: extent,
        length: along,
        width: across,
    };
    let radius = (skin.radius * brush.factor).min(across.min(along) / 2.0);
    let face = brush.color(brush.picture.face.unwrap_or(skin.thumb));
    let shade = skin.relief * SHADE;
    let direction = match axis {
        Axis::Horizontal => (1.0, 0.0),
        Axis::Vertical => (0.0, 1.0),
    };

    let mut content = String::new();
    if shadow > 0.0 {
        let (blur, drop) = (shadow / 2.0, shadow / 2.0);
        let shape = bar.svg(radius, &fill(fade(BLACK, SHADOW_OPACITY)));
        content.push_str(&format!(
            "<filter id=\"blur\" x=\"-1\" y=\"-1\" width=\"3\" height=\"3\">\
             <feGaussianBlur stdDeviation=\"{blur}\"/></filter>\
             <g filter=\"url(#blur)\" transform=\"translate(0 {drop})\">{shape}</g>"
        ));
    }
    if tail > 0.0 {
        // Заливка заходит под движок на его скругление: в углах не остаётся
        // просветов, а полупрозрачный движок не светлеет над ней целиком.
        let (start, length) = match axis {
            Axis::Horizontal => (0.0, before + radius),
            Axis::Vertical => (before + along - radius, after + radius),
        };
        let trail = Bar {
            axis,
            along: start,
            across: extent + ((across - thickness) / 2.0).floor(),
            length,
            width: thickness,
        };
        content.push_str(&trail.svg(0.0, &fill(brush.color(skin.fill))));
    }
    // Движок вогнут посередине, как колпачок фейдера.
    let stops = [
        (0.0, lighten(face, shade)),
        (0.2, face),
        (0.48, darken(face, shade)),
        (0.52, lighten(face, shade / 2.0)),
        (0.8, face),
        (1.0, darken(face, shade)),
    ];
    content.push_str(&gradient("face", direction, &stops));
    content.push_str(&bar.svg(radius, "fill=\"url(#face)\""));
    let border = brush.line(1.0);
    let outline = stroke(brush.color(skin.border), border);
    let edge = bar.inward(border / 2.0);
    content.push_str(&edge.svg((radius - border / 2.0).max(0.0), &outline));
    let line = brush.line(1.2);
    let mark = Bar {
        axis,
        along: before + ((along - line) / 2.0).round(),
        across: extent + border,
        length: line,
        width: across - border * 2.0,
    };
    let ink = brush.color(brush.picture.ink.unwrap_or(skin.mark));
    content.push_str(&mark.svg(0.0, &fill(ink)));

    let image = image(
        axis,
        before + along + after,
        across + extent * 2.0,
        &content,
    );
    let margins = tail_margins(axis, before, after);
    Ok(Sprite::stretched(format, image, margins))
}
