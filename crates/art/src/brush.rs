//! Общее для рисования одной картинки: её оформление, цвета и масштаб.

use image::RgbaImage;
use project::{Art, Glyph, Paint, Palette, Picture, SkinKind};

use crate::paint::{Rgba, darken, lighten};
use crate::preset::Preset;
use crate::raster::{Artwork, Fonts};

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("рисунок «{file}» для картинки {image} не читается: {reason}")]
pub struct ArtError {
    pub image: String,
    pub file: String,
    pub reason: String,
}

pub(crate) struct Brush<'a> {
    pub art: &'a Art,
    pub palette: &'a Palette,
    /// Шрифт надписей.
    pub font: &'a str,
    /// Чем писать буквы: шрифты компьютера и файлы проекта.
    pub fonts: &'a Fonts,
    pub image: &'a str,
    pub picture: Picture,
    pub preset: Preset,
    /// Ширина и высота места на экране, в пикселях.
    pub width: u32,
    pub height: u32,
    pub factor: f32,
}

impl Brush<'_> {
    pub fn skin<S: SkinKind>(&self) -> S {
        self.art.skin(self.picture.skin.as_deref())
    }

    /// Цвет трека сюда не попадает: проверка проекта его не пропускает.
    pub fn color(&self, paint: Paint) -> Rgba {
        self.palette.rgba(paint).unwrap_or_default()
    }

    pub fn pixels(&self, length: f32) -> f32 {
        (length * self.factor).round()
    }

    /// Толщина линии: тонкая линия не исчезает.
    pub fn line(&self, width: f32) -> f32 {
        if width > 0.0 {
            self.pixels(width).max(1.0)
        } else {
            0.0
        }
    }

    /// Знак с учётом набора иконок темы.
    pub fn sign(&self, glyph: Glyph) -> Glyph {
        let own = match &glyph {
            Glyph::Icon(icon) => self.art.signs.get(icon).cloned(),
            _ => None,
        };
        own.map_or(glyph, Glyph::File)
    }

    pub fn open(&self, file: &str) -> Result<Artwork, ArtError> {
        let error = |reason: String| ArtError {
            image: self.image.to_owned(),
            file: file.to_owned(),
            reason,
        };
        let known = self.art.files.get(file);
        let known = known.ok_or_else(|| error("его нет в проекте".into()))?;
        Artwork::open(known).map_err(error)
    }

    /// Точки рисунка в его собственном размере.
    pub fn pixels_of(&self, file: &str) -> Result<RgbaImage, ArtError> {
        let known = self.art.files.get(file).filter(|file| file.svg().is_none());
        match known.map(|file| image::load_from_memory(file.bytes())) {
            // PNG читается без пересчёта прозрачности: точка в точку.
            Some(Ok(image)) => Ok(image.into_rgba8()),
            _ => {
                let artwork = self.open(file)?;
                let (width, height) = artwork.size();
                Ok(artwork.image(width.round() as u32, height.round() as u32))
            }
        }
    }
}

/// Осветляет (`share` больше нуля) или затемняет рисунок.
pub(crate) fn tinted(image: &RgbaImage, share: f32) -> RgbaImage {
    let mut image = image.clone();
    for pixel in image.pixels_mut() {
        pixel.0 = match share {
            share if share >= 0.0 => lighten(pixel.0, share),
            share => darken(pixel.0, -share),
        };
    }
    image
}
