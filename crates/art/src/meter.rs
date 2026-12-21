//! Индикатор уровня: полосы, перегрузка и фон.
//!
//! Полос восемь, парами «погасшая — горящая»: обычный трек, он же после
//! перегрузки, трек с включённой записью и он же после перегрузки. Проверено на
//! REAPER 7.84.

use catalog::{Axis, Format};
use image::{Rgba as Pixel, RgbaImage};
use project::MeterSkin;

use crate::brush::{ArtError, Brush};
use crate::paint::{Rgba, mix};
use crate::sprite::Sprite;

pub(crate) const BANDS: u32 = 8;
const BAND_WIDTH: u32 = 4;
/// Длина полосы. REAPER растягивает её до длины индикатора.
const LENGTH: u32 = 256;
/// Половина картинки перегрузки: погасшая или горящая.
const CLIP: u32 = 4;

struct Colors {
    skin: MeterSkin,
    low: Rgba,
    mid: Rgba,
    high: Rgba,
    background: Rgba,
    armed: Rgba,
}

impl Colors {
    fn new(brush: &Brush) -> Self {
        let skin: MeterSkin = brush.skin();
        Self {
            low: brush.color(skin.low),
            mid: brush.color(skin.mid),
            high: brush.color(skin.high),
            background: brush.color(skin.background),
            armed: brush.color(skin.armed),
            skin,
        }
    }

    /// Цвет на уровне от 0 до 1.
    fn at(&self, level: f32) -> Rgba {
        let (mid, high) = (self.skin.mid_at, self.skin.high_at);
        match level {
            level if level >= high => self.high,
            level if self.skin.smooth && level >= mid => {
                mix(self.mid, self.high, (level - mid) / (high - mid))
            }
            level if level >= mid => self.mid,
            level if self.skin.smooth => mix(self.low, self.mid, level / mid),
            _ => self.low,
        }
    }

    fn dim(&self, color: Rgba) -> Rgba {
        mix(self.background, color, self.skin.unlit)
    }
}

/// Свой рисунок в собственном размере. Число полос он должен выдержать сам.
fn own(brush: &Brush, axis: Axis, parts: u32) -> Result<Option<RgbaImage>, ArtError> {
    let Some(drawing) = &brush.picture.file else {
        return Ok(None);
    };
    let artwork = brush.open(&drawing.normal)?;
    let (width, height) = artwork.size();
    let exact = |length: f32| (length.round() as u32).max(1);
    let divided = |length: f32| exact(length).div_ceil(parts) * parts;
    Ok(Some(match axis {
        Axis::Vertical => artwork.image(divided(width), exact(height)),
        Axis::Horizontal => artwork.image(exact(width), divided(height)),
    }))
}

pub(crate) fn strip(brush: &Brush, axis: Axis) -> Result<Sprite, ArtError> {
    let image = match own(brush, axis, BANDS)? {
        Some(image) => image,
        None => {
            let colors = Colors::new(brush);
            let color = |band: u32, position: u32| {
                let level = (position as f32 + 0.5) / LENGTH as f32;
                let color = colors.at(level);
                let is_lit = band / BAND_WIDTH % 2 == 1;
                let is_armed = band / BAND_WIDTH >= BANDS / 2;
                Pixel(match (is_lit, is_armed) {
                    (true, _) => color,
                    (false, false) => colors.dim(color),
                    // Готовность к записи видна и без сигнала.
                    (false, true) => colors.dim(colors.armed),
                })
            };
            let bands = BANDS * BAND_WIDTH;
            match axis {
                Axis::Vertical => {
                    RgbaImage::from_fn(bands, LENGTH, |x, y| color(x, LENGTH - 1 - y))
                }
                Axis::Horizontal => RgbaImage::from_fn(LENGTH, bands, |x, y| color(y, x)),
            }
        }
    };
    Ok(Sprite::plain(Format::Strip(axis), image))
}

pub(crate) fn clip(brush: &Brush, axis: Axis) -> Result<Sprite, ArtError> {
    let across = match axis {
        Axis::Horizontal => Axis::Vertical,
        Axis::Vertical => Axis::Horizontal,
    };
    let image = match own(brush, across, 2)? {
        Some(image) => image,
        None => {
            let colors = Colors::new(brush);
            let color = |position: u32| {
                let is_lit = position >= CLIP;
                Pixel(if is_lit {
                    colors.high
                } else {
                    colors.dim(colors.high)
                })
            };
            match axis {
                Axis::Horizontal => RgbaImage::from_fn(CLIP * 2, CLIP, |x, _| color(x)),
                Axis::Vertical => RgbaImage::from_fn(CLIP, CLIP * 2, |_, y| color(y)),
            }
        }
    };
    Ok(Sprite::plain(Format::Clip(axis), image))
}

/// Фон индикатора.
pub(crate) fn well(brush: &Brush) -> Result<Sprite, ArtError> {
    let picture = &brush.picture;
    let image = match &picture.file {
        Some(drawing) => brush
            .open(&drawing.normal)?
            .image(brush.width, brush.height),
        None => {
            let own = picture.face.map(|face| brush.color(face));
            let color = own.unwrap_or_else(|| Colors::new(brush).background);
            RgbaImage::from_pixel(CLIP, CLIP, Pixel(color))
        }
    };
    Ok(Sprite::plain(Format::Well, image))
}
