//! Файл `.ReaperTheme`: цвета, режимы наложения, шрифты и папка картинок.

use crate::{Color, Font, FontSlot};

/// Режим наложения (`*_drawmode`): как цвет ложится на то, что под ним.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drawmode {
    /// 0 обычный, 1 сложение, 2 осветление, 3 умножение, 4 перекрытие, 254 HSV.
    pub blend: u8,
    /// Непрозрачность, 0…1.
    pub alpha: f32,
}

impl Drawmode {
    /// Младший байт — режим, выше — непрозрачность в 1/256 со сдвигом 0x200.
    pub fn to_number(self) -> i32 {
        const ALPHA_ZERO: i32 = 0x200;
        const ALPHA_RANGE: f32 = 256.0;
        let alpha = (self.alpha.clamp(0.0, 1.0) * ALPHA_RANGE).round() as i32;
        (alpha + ALPHA_ZERO) << 8 | i32::from(self.blend)
    }
}

/// Папка картинок темы с этим именем.
///
/// REAPER для Windows читает её имя в кодировке системы, а не в UTF-8: папку с
/// русским именем он не находит и рисует встроенные панели. Поэтому имя, в
/// котором есть не только ASCII, заменяется постоянным кодом.
pub fn image_folder(theme: &str) -> String {
    if theme.is_ascii() {
        return theme.to_owned();
    }
    // FNV-1a: результат не зависит от версии программы и компилятора.
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0100_0000_01b3;
    let hash = theme.bytes().fold(OFFSET, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(PRIME)
    });
    format!("reaforge-{hash:016x}")
}

#[derive(Clone, Debug, PartialEq)]
pub struct ColorFile {
    image_folder: String,
    numbers: Vec<(String, i32)>,
    fonts: Vec<(String, String)>,
}

impl ColorFile {
    pub fn new(theme: &str) -> Self {
        Self {
            image_folder: image_folder(theme),
            numbers: Vec::new(),
            fonts: Vec::new(),
        }
    }

    pub fn set_color(&mut self, key: &str, color: Color) {
        self.set_number(key, color.to_colorref());
    }

    /// Флаг или режим наложения.
    pub fn set_number(&mut self, key: &str, value: i32) {
        put(&mut self.numbers, key.to_owned(), value);
    }

    pub fn set_font(&mut self, slot: FontSlot, font: Font) {
        put(&mut self.fonts, slot.key(), font.encode());
    }

    pub fn to_text(&self) -> String {
        let mut text = String::from("[color theme]\n");
        for (key, value) in &self.numbers {
            text.push_str(&format!("{key}={value}\n"));
        }
        text.push_str("[REAPER]\n");
        for (key, value) in &self.fonts {
            text.push_str(&format!("{key}={value}\n"));
        }
        text.push_str(&format!("ui_img={}\n", self.image_folder));
        text
    }
}

fn put<T>(entries: &mut Vec<(String, T)>, key: String, value: T) {
    match entries.iter_mut().find(|(known, _)| *known == key) {
        Some((_, slot)) => *slot = value,
        None => entries.push((key, value)),
    }
}
