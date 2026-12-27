//! Образец вида: по нему вид выбирают из списка.

use catalog::{Axis, Format};
use image::imageops::{self, FilterType};
use image::{Rgba as Pixel, RgbaImage};
use project::{Art, Icon, Paint, Palette, Picture, Role, Shape, Skin};

use crate::brush::{ArtError, Brush};
use crate::preset::Preset;
use crate::raster::Fonts;
use crate::sprite::Sprite;
use crate::{KNOB_FRAMES, button, fader, item, knob, meter, plate, row, scrollbar};

/// Размер образца при 100 %. Рисуется он вдвое крупнее, для чётких экранов.
pub const SAMPLE_SIZE: (u32, u32) = (64, 28);
const FACTOR: u32 = 2;
/// Какая часть индикатора горит, где стоит движок и куда повёрнута ручка.
const LEVEL: f32 = 0.85;
const POSITION: f32 = 0.7;

/// Рисует образец вида в цветах палитры.
pub fn sample(shape: &Shape, palette: &Palette) -> RgbaImage {
    let skin = Skin {
        id: String::new(),
        shape: shape.clone(),
    };
    let art = Art {
        skins: vec![skin],
        ..Art::default()
    };
    let mut canvas = RgbaImage::new(SAMPLE_SIZE.0 * FACTOR, SAMPLE_SIZE.1 * FACTOR);
    // Букв в образце нет: шрифты проекта ему не нужны.
    let fonts = Fonts::default();
    let sketch = Sketch {
        art: &art,
        palette,
        fonts: &fonts,
    };
    sketch
        .draw(shape, &mut canvas)
        .expect("образец не читает рисунков, поэтому и ошибиться не может");
    canvas
}

struct Sketch<'a> {
    art: &'a Art,
    palette: &'a Palette,
    fonts: &'a Fonts,
}

impl Sketch<'_> {
    fn brush(&self, width: u32, height: u32, lamp: Option<Role>) -> Brush<'_> {
        Brush {
            art: self.art,
            palette: self.palette,
            font: "",
            fonts: self.fonts,
            image: "",
            picture: Picture::default(),
            preset: Preset {
                icon: Some(Icon::Power),
                lamp,
            },
            width: width * FACTOR,
            height: height * FACTOR,
            factor: FACTOR as f32,
        }
    }

    fn draw(&self, shape: &Shape, canvas: &mut RgbaImage) -> Result<(), ArtError> {
        let (width, height) = canvas.dimensions();
        match shape {
            Shape::Button(_) => {
                for (left, lamp) in [(6, None), (36, Some(Role::Accent))] {
                    let sprite = button::draw(&self.brush(22, 22, lamp))?;
                    let (x, y) = (i64::from(left * FACTOR), i64::from(3 * FACTOR));
                    if let Some(shadow) = &sprite.overlay {
                        let (left, top) = (shadow.extent.left, shadow.extent.top);
                        let at = (x - i64::from(left), y - i64::from(top));
                        imageops::overlay(canvas, &shadow.cell(0), at.0, at.1);
                    }
                    imageops::overlay(canvas, &sprite.cell(0), x, y);
                }
            }
            Shape::Fader(_) => {
                let brush = self.brush(56, 22, None);
                let groove = fader::groove(&brush, Axis::Horizontal)?;
                let groove = groove.frame(0, brush.width, brush.height);
                center(canvas, &groove, 0.5);
                let thumb = fader::thumb(&brush, Axis::Horizontal, brush.width)?;
                let edge = thumb.margins;
                let cell = thumb.cell(0);
                let body = cell.width() - edge.left - edge.right;
                let x = canvas.width() as f32 * POSITION - (edge.left + body / 2) as f32;
                // Заливка начинается там же, где жёлоб.
                let start = (canvas.width() as f32 - brush.width as f32) / 2.0;
                let hidden = match edge.left > edge.right {
                    true => (start - x).max(0.0).round() as u32,
                    false => 0,
                };
                let shown =
                    imageops::crop_imm(&cell, hidden, 0, cell.width() - hidden, cell.height());
                let y = (canvas.height() as f32 - cell.height() as f32) / 2.0;
                let at = (x.round() as i64 + i64::from(hidden), y.round() as i64);
                imageops::overlay(canvas, &shown.to_image(), at.0, at.1);
            }
            Shape::Knob(_) => {
                let stack = knob::draw(&self.brush(24, 24, None), false)?;
                let frame = (POSITION * (KNOB_FRAMES - 1) as f32).round() as u32;
                center(canvas, &stack.cell(frame), 0.5);
            }
            Shape::Meter(_) => {
                let brush = self.brush(56, 8, None);
                let strip = meter::strip(&brush, Axis::Horizontal)?;
                let size = (brush.width, brush.height);
                let mut whole = strip.frame(0, size.0, size.1);
                let lit = strip.frame(1, size.0, size.1);
                let level = (size.0 as f32 * LEVEL) as u32;
                let lit = imageops::crop_imm(&lit, 0, 0, level, size.1).to_image();
                imageops::overlay(&mut whole, &lit, 0, 0);
                let marks = meter::overlay(&brush, 0)?;
                imageops::overlay(&mut whole, &marks.cell(0), 0, 0);
                let start = i64::from((height - size.1) / 2);
                imageops::overlay(canvas, &whole, i64::from((width - size.0) / 2), start);
            }
            Shape::Plate(_) => {
                let brush = self.brush(56, 22, None);
                let (image, margins) = plate::plate(&brush, "normal", None);
                let plate = Sprite::stretched(Format::Backdrop, image, margins);
                center(canvas, &plate.frame(0, brush.width, brush.height), 0.5);
            }
            Shape::Item(_) => {
                let brush = self.brush(56, 22, None);
                let clip = item::draw(&brush, "normal", Paint::role(Role::Panel))?;
                let color = Pixel(brush.color(Paint::role(Role::Accent)));
                let mut whole = RgbaImage::from_pixel(brush.width, brush.height, color);
                imageops::overlay(&mut whole, &clip.frame(0, brush.width, brush.height), 0, 0);
                center(canvas, &whole, 0.5);
            }
            Shape::Scroll(_) => {
                let bar = scrollbar::sample(&self.brush(1, 1, None), 56);
                let size = (bar.width() * FACTOR, bar.height() * FACTOR);
                let bar = imageops::resize(&bar, size.0, size.1, FilterType::CatmullRom);
                center(canvas, &bar, 0.5);
            }
            Shape::Row(_) => {
                for (line, state) in ["on", "bypass"].into_iter().enumerate() {
                    let brush = self.brush(56, 12, None);
                    let sprite = row::draw(&brush, state)?;
                    let image = sprite.frame(0, brush.width, brush.height);
                    let top = (2 + line as u32 * 12) * FACTOR;
                    imageops::overlay(canvas, &image, i64::from(4 * FACTOR), i64::from(top));
                }
            }
        }
        Ok(())
    }
}

/// Кладёт картинку посередине высоты, а по ширине — в эту долю.
fn center(canvas: &mut RgbaImage, image: &RgbaImage, share: f32) {
    let x = (canvas.width() as f32 * share - image.width() as f32 / 2.0).round();
    let y = (canvas.height() as f32 - image.height() as f32) / 2.0;
    imageops::overlay(canvas, image, x as i64, y.round() as i64);
}
