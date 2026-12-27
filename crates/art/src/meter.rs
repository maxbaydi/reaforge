//! Индикатор уровня: полосы, перегрузка и фон.
//!
//! Полос восемь, парами «погасшая — горящая»: обычный трек, он же после
//! перегрузки, трек с включённой записью и он же после перегрузки. Проверено на
//! REAPER 7.84.

use catalog::{Axis, Format, METER_LEVELS, METER_TOP, level_min_height, level_share};
use image::{Rgba as Pixel, RgbaImage};
use project::MeterSkin;

use crate::brush::{ArtError, Brush};
use crate::paint::{Rgba, darken, fade, lighten, mix};
use crate::sprite::Sprite;

pub(crate) const BANDS: u32 = 8;
const BAND_WIDTH: u32 = 8;
/// Длина полосы. REAPER растягивает её до длины индикатора.
const LENGTH: u32 = 256;
/// Половина картинки перегрузки: погасшая или горящая.
const CLIP: u32 = 4;
/// Толщина деления шкалы.
const TICK: f32 = 1.0;
/// Насколько самая выпуклая полоса светлее посередине и темнее по краям.
const ROUNDNESS: f32 = 0.6;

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

    /// Цвет выпуклой полосы на этом месте поперёк неё.
    fn round(&self, color: Rgba, across: u32) -> Rgba {
        // От −1 до 1: край, середина, край.
        let place = (across as f32 * 2.0 + 1.0) / BAND_WIDTH as f32 - 1.0;
        let light = self.skin.relief * ROUNDNESS * (0.5 - place * place);
        match light {
            light if light >= 0.0 => lighten(color, light),
            light => darken(color, -light),
        }
    }
}

/// Есть ли что рисовать поверх индикатора такого вида.
pub(crate) fn has_overlay(skin: &MeterSkin) -> bool {
    skin.segment > 0.0 || skin.ticks
}

/// Сегменты и деления во весь индикатор. Нижние `foot` точек накладка закрывает,
/// но шкалы под ними нет.
pub(crate) fn overlay(brush: &Brush, foot: u32) -> Result<Sprite, ArtError> {
    let (width, height) = (brush.width, brush.height);
    if let Some(drawing) = &brush.picture.file {
        let image = brush.open(&drawing.normal)?.image(width, height);
        return Ok(Sprite::plain(Format::Overlay, image));
    }
    let skin: MeterSkin = brush.skin();
    let is_tall = height > width;
    let length = if is_tall { height } else { width };
    let foot = if is_tall { foot } else { 0 };
    let room = length.saturating_sub(foot);
    // Цвет каждой строки, считая от тихого конца шкалы.
    let mut rows = vec![Rgba::default(); length as usize];
    if skin.segment > 0.0 {
        let gap = brush.line(skin.segment_gap) as usize;
        let segment = brush.line(skin.segment) as usize;
        // Просвет тоньше пикселя виден слабее, а не толще, чем просили.
        let strength = (skin.segment_gap * brush.factor).min(1.0);
        let ground = fade(brush.color(skin.background), strength);
        for (from, row) in rows[foot as usize..].iter_mut().enumerate() {
            if from % (segment + gap) >= segment {
                *row = ground;
            }
        }
    }
    if skin.ticks {
        let ink = brush.color(skin.tick);
        let thickness = brush.line(TICK);
        let base = room as f32 / brush.factor;
        let is_shown =
            |level: &i32| (*level as f32) < METER_TOP && level_min_height(*level) <= base;
        for level in METER_LEVELS.into_iter().filter(is_shown) {
            let share = 1.0 - level_share(level as f32);
            let start = foot as f32 + room as f32 * share - thickness / 2.0;
            let start = start.round().max(0.0) as usize;
            for row in rows.iter_mut().skip(start).take(thickness as usize) {
                *row = ink;
            }
        }
    }
    let image = RgbaImage::from_fn(width, height, |x, y| {
        Pixel(rows[if is_tall { height - 1 - y } else { x } as usize])
    });
    Ok(Sprite::plain(Format::Overlay, image))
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
                let color = match (is_lit, is_armed) {
                    (true, _) => color,
                    (false, false) => colors.dim(color),
                    // Готовность к записи видна и без сигнала.
                    (false, true) => colors.dim(colors.armed),
                };
                Pixel(colors.round(color, band % BAND_WIDTH))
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
