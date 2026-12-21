//! Снимок окна и поиск цветов на нём.

use image::RgbImage;
use walter::Area;

pub type Rgb = [u8; 3];

pub struct Picture {
    image: RgbImage,
}

impl Picture {
    pub fn new(image: RgbImage) -> Self {
        Self { image }
    }

    pub fn size(&self) -> (u32, u32) {
        self.image.dimensions()
    }

    /// Прямоугольник, который занимают цвета, подходящие под условие.
    pub fn find(&self, matches: impl Fn(Rgb) -> bool) -> Option<Area> {
        self.find_inside(None, matches)
    }

    /// То же внутри `region`; координаты результата — от его угла.
    pub fn find_inside(&self, region: Option<Area>, matches: impl Fn(Rgb) -> bool) -> Option<Area> {
        let (width, height) = self.image.dimensions();
        let region = region.unwrap_or(Area {
            left: 0.0,
            top: 0.0,
            right: width as f32,
            bottom: height as f32,
        });
        let mut found: Option<Area> = None;
        for y in region.top as u32..(region.bottom as u32).min(height) {
            for x in region.left as u32..(region.right as u32).min(width) {
                if !matches(self.image.get_pixel(x, y).0) {
                    continue;
                }
                let (x, y) = (x as f32 - region.left, y as f32 - region.top);
                let area = found.get_or_insert(Area {
                    left: x,
                    top: y,
                    right: x + 1.0,
                    bottom: y + 1.0,
                });
                area.left = area.left.min(x);
                area.top = area.top.min(y);
                area.right = area.right.max(x + 1.0);
                area.bottom = area.bottom.max(y + 1.0);
            }
        }
        found
    }

    pub fn pixel(&self, x: u32, y: u32) -> Option<Rgb> {
        self.image.get_pixel_checked(x, y).map(|pixel| pixel.0)
    }
}
