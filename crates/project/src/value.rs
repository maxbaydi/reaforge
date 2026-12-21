//! Значения свойств и цвета с прозрачностью.

use std::fmt;
use std::str::FromStr;

use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use theme_io::{Color, ParseColorError};

use crate::Role;

/// Значение свойства. Что оно означает, определяет единица свойства. В файле —
/// `true`, число или строка с цветом.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Value {
    Flag(bool),
    Number(f32),
    Paint(Paint),
}

/// Цвет элемента. В файле — `#rrggbb`, `#rrggbbaa`, имя из палитры или `track`;
/// после имени можно указать непрозрачность: `accent/80`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum Paint {
    Fixed {
        color: Color,
        alpha: u8,
    },
    /// Цвет палитры темы.
    Role {
        role: Role,
        alpha: u8,
    },
    /// Цвет, который пользователь назначил треку.
    Track {
        alpha: u8,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("ожидался цвет #rrggbb, #rrggbbaa, имя цвета палитры или track, получено «{0}»")]
pub struct ParsePaintError(String);

const OPAQUE: u8 = u8::MAX;
const TRACK: &str = "track";
/// Длина `#rrggbb`: дальше может идти непрозрачность.
const COLOR_LENGTH: usize = 7;

impl Paint {
    pub fn solid(color: Color) -> Self {
        Self::Fixed {
            color,
            alpha: OPAQUE,
        }
    }

    pub const fn role(role: Role) -> Self {
        Self::Role {
            role,
            alpha: OPAQUE,
        }
    }
}

impl fmt::Display for Paint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Fixed {
                color,
                alpha: OPAQUE,
            } => write!(f, "{color}"),
            Self::Fixed { color, alpha } => write!(f, "{color}{alpha:02x}"),
            Self::Role {
                role,
                alpha: OPAQUE,
            } => write!(f, "{}", role.name()),
            Self::Role { role, alpha } => write!(f, "{}/{alpha:02x}", role.name()),
            Self::Track { alpha: OPAQUE } => write!(f, "{TRACK}"),
            Self::Track { alpha } => write!(f, "{TRACK}/{alpha:02x}"),
        }
    }
}

impl FromStr for Paint {
    type Err = ParsePaintError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let error = || ParsePaintError(text.to_owned());
        let alpha = |digits: &str| u8::from_str_radix(digits, 16).map_err(|_| error());
        let (name, digits) = text.split_once('/').unwrap_or((text, ""));
        if name == TRACK || Role::from_name(name).is_some() {
            let alpha = match digits {
                "" => OPAQUE,
                digits => alpha(digits)?,
            };
            let named = Role::from_name(name).map(|role| Self::Role { role, alpha });
            return Ok(named.unwrap_or(Self::Track { alpha }));
        }
        let color = |text: &str| text.parse().map_err(|_: ParseColorError| error());
        match text.split_at_checked(COLOR_LENGTH) {
            Some((color_text, digits)) if !digits.is_empty() => Ok(Self::Fixed {
                color: color(color_text)?,
                alpha: alpha(digits)?,
            }),
            _ => Ok(Self::solid(color(text)?)),
        }
    }
}

impl TryFrom<String> for Paint {
    type Error = ParsePaintError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<Paint> for String {
    fn from(paint: Paint) -> Self {
        paint.to_string()
    }
}

impl Serialize for Value {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // До этого предела `f32` хранит целые точно.
        const EXACT: f32 = 16_777_216.0;
        match *self {
            Self::Flag(flag) => serializer.serialize_bool(flag),
            // Целые числа пишутся без дробной части.
            Self::Number(number) if number.fract() == 0.0 && number.abs() < EXACT => {
                serializer.serialize_i32(number as i32)
            }
            Self::Number(number) => serializer.serialize_f32(number),
            Self::Paint(paint) => paint.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for Value {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(ValueVisitor)
    }
}

struct ValueVisitor;

impl Visitor<'_> for ValueVisitor {
    type Value = Value;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "true, false, число или цвет")
    }

    fn visit_bool<E: de::Error>(self, flag: bool) -> Result<Value, E> {
        Ok(Value::Flag(flag))
    }

    fn visit_i64<E: de::Error>(self, number: i64) -> Result<Value, E> {
        Ok(Value::Number(number as f32))
    }

    fn visit_u64<E: de::Error>(self, number: u64) -> Result<Value, E> {
        Ok(Value::Number(number as f32))
    }

    fn visit_f64<E: de::Error>(self, number: f64) -> Result<Value, E> {
        Ok(Value::Number(number as f32))
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<Value, E> {
        text.parse().map(Value::Paint).map_err(E::custom)
    }
}
