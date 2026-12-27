//! Пластина: фон панели, поля или имени.

use catalog::Format;
use image::{Rgba as Pixel, RgbaImage, imageops};
use project::PlateSkin;
use theme_io::Margins;

use crate::brush::{ArtError, Brush};
use crate::paint::{BLACK, Flat, Rect, WHITE, darken, document, fade, gradient, lighten, stroke};
use crate::plan::Slot;
use crate::raster::render;
use crate::sprite::Sprite;

/// Насколько переход цвета сверху вниз заметен при полном объёме. Пластины
/// большие, поэтому переход слабее, чем у кнопок.
const SHADE: f32 = 0.18;
/// Непрозрачность светлой кромки сверху и тени внутри утопленной пластины.
const GLOSS: f32 = 0.35;
const SHADOW: f32 = 0.7;
/// Глубина тени внутри утопленной пластины, в пикселях при 100 %.
const SHADOW_DEPTH: f32 = 5.0;
/// Середина, которую REAPER растягивает.
const STRETCHED: f32 = 4.0;
/// Сторона одноцветного фона.
const PLAIN_SIDE: u32 = 4;

pub(crate) fn draw(brush: &Brush, slot: &Slot) -> Result<Sprite, ArtError> {
    let picture = &brush.picture;
    let whole = (brush.width, brush.height);
    let (image, margins) = match (&picture.file, &picture.skin) {
        (Some(drawing), _) => {
            let artwork = brush.open(&drawing.normal)?;
            let (width, height) = whole;
            // Середине, которую REAPER растягивает, нужно хоть что-то.
            let most = match slot.is_fixed {
                true => 0,
                false => width.min(height).saturating_sub(1) / 2,
            };
            let edge = (brush.pixels(drawing.edge) as u32).min(most);
            let margins = Margins {
                left: edge,
                top: edge,
                right: edge,
                bottom: edge,
            };
            let image = artwork.fitted(width, height, drawing.fit, brush.factor);
            (image, margins)
        }
        (None, Some(_)) => plate(brush, slot.state, slot.is_fixed.then_some(whole)),
        // Без вида, рисунка и цвета фон прозрачен: иначе REAPER нарисует
        // встроенный.
        (None, None) => {
            let face = picture.face.or(slot.fill);
            let color = face.map_or([0; 4], |face| brush.color(face));
            let (width, height) = match slot.is_fixed {
                true => whole,
                false => (PLAIN_SIDE, PLAIN_SIDE),
            };
            let mut image = RgbaImage::from_pixel(width, height, Pixel(color));
            let mut margins = Margins::default();
            if let Some(line) = slot.line {
                margins.bottom = brush.line(1.0) as u32;
                let ink = RgbaImage::from_pixel(width, margins.bottom, Pixel(brush.color(line)));
                let top = height - margins.bottom;
                imageops::replace(&mut image, &ink, 0, i64::from(top));
            }
            (image, margins)
        }
    };
    let image = match slot.under {
        Some(under) => {
            let [r, g, b, _] = brush.color(under);
            let mut whole =
                RgbaImage::from_pixel(image.width(), image.height(), Pixel([r, g, b, u8::MAX]));
            imageops::overlay(&mut whole, &image, 0, 0);
            // Наложение округляет: полупрозрачный край даёт 254 вместо 255.
            whole.pixels_mut().for_each(|pixel| pixel[3] = u8::MAX);
            whole
        }
        None => image,
    };
    Ok(Sprite::stretched(Format::Backdrop, image, margins))
}

/// Пластина с неподвижными краями, а если размер задан — ровно такая.
pub(crate) fn plate(brush: &Brush, state: &str, size: Option<(u32, u32)>) -> (RgbaImage, Margins) {
    let skin: PlateSkin = brush.skin();
    let face = brush.picture.face.unwrap_or(skin.face_of(state));
    let face = brush.color(face);
    let inset = brush.pixels(skin.inset);
    let border = brush.line(skin.border_width);
    let line = brush.line(1.0);
    let radius = skin.radius * brush.factor;
    let depth = match skin.sunken && skin.relief > 0.0 {
        true => brush.pixels(SHADOW_DEPTH),
        false => 0.0,
    };
    // Всё, что лежит у края, растягивать нельзя.
    let edge = inset + radius.ceil().max(border + line).max(border + depth);
    let least = edge * 2.0 + STRETCHED;
    let (width, height) = match size {
        Some((width, height)) => (width as f32, height as f32),
        None => (least, least.max(brush.height as f32)),
    };
    let rect = Rect {
        left: inset,
        top: inset,
        width: width - inset * 2.0,
        height: height - inset * 2.0,
        radius,
        flat: Flat::default(),
    };

    let shade = skin.relief * SHADE;
    let (light, dark) = (lighten(face, shade), darken(face, shade));
    let ends = match skin.sunken {
        true => [(0.0, dark), (1.0, face)],
        false => [(0.0, light), (1.0, dark)],
    };
    let mut content = gradient("face", (0.0, 1.0), &ends);
    content.push_str(&rect.draw(0.0, "fill=\"url(#face)\""));
    if depth > 0.0 {
        let shadow = fade(BLACK, skin.relief * SHADOW);
        let stops = [(0.0, shadow), (depth / rect.height, fade(shadow, 0.0))];
        content.push_str(&gradient("shadow", (0.0, 1.0), &stops));
        content.push_str(&rect.draw(border, "fill=\"url(#shadow)\""));
    } else if skin.relief > 0.0 {
        let gloss = fade(WHITE, skin.relief * GLOSS);
        let stops = [(0.0, gloss), (edge / rect.height, fade(gloss, 0.0))];
        content.push_str(&gradient("gloss", (0.0, 1.0), &stops));
        let paint = format!("fill=\"none\" stroke=\"url(#gloss)\" stroke-width=\"{line}\"");
        content.push_str(&rect.draw(border + line / 2.0, &paint));
    }
    if border > 0.0 {
        let paint = stroke(brush.color(skin.border), border);
        content.push_str(&rect.draw(border / 2.0, &paint));
    }
    let edge = match size {
        Some(_) => 0,
        None => edge as u32,
    };
    let margins = Margins {
        left: edge,
        top: edge,
        right: edge,
        bottom: edge,
    };
    (render(&document(width, height, &content)), margins)
}
