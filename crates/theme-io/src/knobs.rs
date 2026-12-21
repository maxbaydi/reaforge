//! Ленты ручек (`*_knob_stack`): кадры поворота вдоль длинной стороны.

use image::{GenericImageView, RgbaImage};

use crate::Sliced;

/// Лента кадров ручки.
#[derive(Clone, Debug)]
pub struct KnobStack {
    image: RgbaImage,
    vertical: bool,
    /// Длина кадра вдоль ленты.
    step: u32,
}

impl KnobStack {
    /// Разбирает картинку темы. Без розовых линий кадр квадратный, по меньшей
    /// стороне; с ними длину кадра задаёт розовый отрезок.
    pub fn new(image: &RgbaImage) -> Self {
        let Sliced { image, margins } = Sliced::new(image.clone());
        let (width, height) = image.dimensions();
        let vertical = height >= width;
        let (marked, square) = if vertical {
            (margins.top, width)
        } else {
            (margins.left, height)
        };
        let step = if marked > 0 { marked } else { square };
        Self {
            image,
            vertical,
            step,
        }
    }

    /// Ширина и высота одного кадра.
    pub fn frame_size(&self) -> (u32, u32) {
        let (width, height) = self.image.dimensions();
        if self.vertical {
            (width, self.step)
        } else {
            (self.step, height)
        }
    }

    pub fn len(&self) -> u32 {
        let (width, height) = self.image.dimensions();
        let length = if self.vertical { height } else { width };
        length.checked_div(self.step).unwrap_or(0)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn frames(&self) -> impl Iterator<Item = RgbaImage> {
        let (width, height) = self.frame_size();
        (0..self.len()).map(move |index| {
            let offset = index * self.step;
            let (x, y) = if self.vertical {
                (0, offset)
            } else {
                (offset, 0)
            };
            self.image.view(x, y, width, height).to_image()
        })
    }
}
