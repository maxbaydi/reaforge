//! Строка списка эффектов и посылов: три кадра друг под другом.

use catalog::{Axis, Format};
use image::RgbaImage;
use project::RowSkin;
use theme_io::Margins;

use crate::brush::{ArtError, Brush, tinted};
use crate::paint::{document, fill};
use crate::raster::render;
use crate::sprite::{Sprite, join};

/// Сколько пикселей середины растягивается по ширине списка.
const STRETCHED: f32 = 2.0;

pub(crate) fn draw(brush: &Brush, state: &str) -> Result<Sprite, ArtError> {
    let skin: RowSkin = brush.skin();
    let height = brush.height as f32;
    let (normal, edge) = match &brush.picture.file {
        Some(drawing) => {
            let artwork = brush.open(&drawing.normal)?;
            let (w, h) = artwork.size();
            let width = ((w * height / h).round() as u32).max(3);
            (artwork.image(width, brush.height), (width - 1) / 2)
        }
        None => {
            let paint = match state {
                "on" => skin.on,
                "bypass" | "mute" => skin.bypass,
                "offline" => skin.offline,
                _ => skin.empty,
            };
            let color = brush.color(brush.picture.face.unwrap_or(paint));
            let inner = height - brush.line(skin.gap);
            let radius = (skin.radius * brush.factor).min(inner / 2.0);
            let edge = radius.ceil().max(1.0);
            let width = edge * 2.0 + STRETCHED;
            let bar = format!(
                "<rect width=\"{width}\" height=\"{inner}\" rx=\"{radius}\" {}/>",
                fill(color)
            );
            (render(&document(width, height, &bar)), edge as u32)
        }
    };
    let frames: [RgbaImage; 3] = [
        normal.clone(),
        tinted(&normal, skin.hover),
        tinted(&normal, -skin.hover),
    ];
    let margins = Margins {
        left: edge,
        right: edge,
        top: 1,
        bottom: 1,
    };
    let image = join(&frames, Axis::Vertical);
    Ok(Sprite::stretched(Format::Row, image, margins))
}
