//! Цвет и его запись в `.ReaperTheme`.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// В файлах проекта — строка `#rrggbb`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("ожидался цвет #rgb или #rrggbb, получено «{0}»")]
pub struct ParseColorError(String);

impl Color {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Число для `.ReaperTheme`: `0x00BBGGRR`, красный — младший байт.
    pub fn to_colorref(self) -> i32 {
        i32::from_le_bytes([self.r, self.g, self.b, 0])
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}

impl FromStr for Color {
    type Err = ParseColorError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let error = || ParseColorError(text.to_owned());
        let trimmed = text.trim();
        let digits: Vec<u8> = trimmed
            .strip_prefix('#')
            .unwrap_or(trimmed)
            .chars()
            .map(|c| c.to_digit(16).map(|digit| digit as u8).ok_or_else(error))
            .collect::<Result<_, _>>()?;
        match digits[..] {
            // В короткой записи каждая цифра повторяется: `f` — это `ff`.
            [r, g, b] => Ok(Self::new(r * 0x11, g * 0x11, b * 0x11)),
            [r1, r0, g1, g0, b1, b0] => Ok(Self::new(r1 << 4 | r0, g1 << 4 | g0, b1 << 4 | b0)),
            _ => Err(error()),
        }
    }
}

impl TryFrom<String> for Color {
    type Error = ParseColorError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<Color> for String {
    fn from(color: Color) -> Self {
        color.to_string()
    }
}
