//! Палитра темы: цвета по назначению.
//!
//! Набор назначений у всех тем один, поэтому палитру можно перенести из одной
//! темы в другую целиком.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use theme_io::Color;

use crate::Paint;
use crate::names::named;

named! {
    /// Назначение цвета.
    Role {
        /// Фон окон и списков.
        Ground = "ground",
        Panel = "panel",
        /// Панель, которая выделяется: папка, мастер, транспорт.
        PanelRaised = "panel-raised",
        /// Вложенная панель: огибающая.
        PanelSunken = "panel-sunken",
        Selected = "selected",
        /// Разделители и обводки.
        Line = "line",
        /// Поля ввода, желобы фейдеров и фон индикаторов.
        Field = "field",
        /// Кнопки и ручки.
        Control = "control",
        Text = "text",
        TextQuiet = "text-quiet",
        TextBright = "text-bright",
        Accent = "accent",
        Mute = "mute",
        Solo = "solo",
        Record = "record",
        Monitor = "monitor",
        Effects = "effects",
        Automation = "automation",
        MeterLow = "meter-low",
        MeterMid = "meter-mid",
        MeterHigh = "meter-high",
    }
}

impl Role {
    /// Цвет, который действует, пока тема не задала свой.
    fn default_color(self) -> Color {
        let [r, g, b] = match self {
            Self::Ground => [0x1f, 0x21, 0x24],
            Self::Panel => [0x2a, 0x2c, 0x30],
            Self::PanelRaised => [0x32, 0x35, 0x3a],
            Self::PanelSunken => [0x25, 0x27, 0x2b],
            Self::Selected => [0x3c, 0x41, 0x48],
            Self::Line => [0x1b, 0x1d, 0x20],
            Self::Field => [0x17, 0x19, 0x1b],
            Self::Control => [0x45, 0x49, 0x50],
            Self::Text => [0xd6, 0xd8, 0xdc],
            Self::TextQuiet => [0x9d, 0xa2, 0xab],
            Self::TextBright => [0xff, 0xff, 0xff],
            Self::Accent => [0x4d, 0x9f, 0xe0],
            Self::Mute => [0x3f, 0xa7, 0xd6],
            Self::Solo => [0xe9, 0xc4, 0x46],
            Self::Record => [0xe5, 0x48, 0x4d],
            Self::Monitor => [0xe8, 0x95, 0x3a],
            Self::Effects => [0x5b, 0x9b, 0xd5],
            Self::Automation => [0x5f, 0xb5, 0x72],
            Self::MeterLow => [0x4f, 0xae, 0x62],
            Self::MeterMid => [0xe0, 0xb1, 0x3c],
            Self::MeterHigh => [0xd9, 0x48, 0x3b],
        };
        Color::new(r, g, b)
    }
}

/// Цвета темы. Незаданные берутся по умолчанию.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Palette(BTreeMap<Role, Color>);

impl Palette {
    pub fn color(&self, role: Role) -> Color {
        let own = self.0.get(&role).copied();
        own.unwrap_or_else(|| role.default_color())
    }

    pub fn set(&mut self, role: Role, color: Color) {
        self.0.insert(role, color);
    }

    /// Красный, зелёный, синий и непрозрачность. `None` — цвет трека: его знает
    /// только REAPER.
    pub fn rgba(&self, paint: Paint) -> Option<[u8; 4]> {
        let (color, alpha) = match paint {
            Paint::Fixed { color, alpha } => (color, alpha),
            Paint::Role { role, alpha } => (self.color(role), alpha),
            Paint::Track { .. } => return None,
        };
        Some([color.r, color.g, color.b, alpha])
    }
}
