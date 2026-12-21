//! Цвета, которые REAPER берёт из `.ReaperTheme`: окна, аранжировка, MIDI.
//!
//! Их около четырёхсот, и почти все выводятся из палитры. Таблица
//! `assets/colors.txt` говорит, как именно; тема может заменить любой цвет
//! своим. Поэтому новая палитра перекрашивает REAPER целиком.

use std::sync::LazyLock;

use theme_io::{Color, Drawmode};

use crate::names::named;
use crate::{Palette, Project, Role};

const TABLE: &str = include_str!("../assets/colors.txt");

named! {
    /// Часть REAPER, которую красит цвет.
    Area {
        Windows = "windows",
        Lists = "lists",
        Arrange = "arrange",
        Markers = "markers",
        Items = "items",
        Lanes = "lanes",
        Tracks = "tracks",
        Mixer = "mixer",
        Meters = "meters",
        Transport = "transport",
        Envelopes = "envelopes",
        Midi = "midi",
        Wiring = "wiring",
        Groups = "groups",
    }
}

/// Ключ `.ReaperTheme`.
#[derive(Clone, Debug, PartialEq)]
pub struct ColorKey {
    pub key: String,
    pub area: Area,
    pub source: Source,
    /// Название по-русски и по-английски. У ключей, которые не цвета, его нет.
    pub names: Option<(String, String)>,
}

/// Откуда берётся значение ключа, пока тема не задала своё.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Source {
    Blend(Blend),
    /// Чёрный или белый: что лучше читается на этом цвете.
    Ink(Blend),
    /// Насыщенный цвет с этим оттенком, в градусах.
    Hue(f32),
    Fixed(Color),
    /// Как у другого ключа, даже если тема задала ему свой цвет.
    Same(&'static str),
    /// Чёрный или белый: что лучше читается на цвете другого ключа.
    InkOn(&'static str),
    /// Между цветами двух ключей: доля второго, 0…1.
    Between(&'static str, &'static str, f32),
    /// Не цвет: режим наложения или переключатель.
    Number(i32),
}

/// Путь от одного цвета палитры к другому.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blend {
    pub from: Role,
    pub to: Role,
    /// Доля второго цвета, 0…1.
    pub share: f32,
}

/// Все ключи REAPER 7 по областям.
pub fn color_keys() -> &'static [ColorKey] {
    static KEYS: LazyLock<Vec<ColorKey>> =
        LazyLock::new(|| parse(TABLE).expect("таблица входит в программу и проверена тестом"));
    &KEYS
}

/// Ключ с этим именем.
pub fn color_key(key: &str) -> Option<&'static ColorKey> {
    color_keys().iter().find(|known| known.key == key)
}

impl Project {
    /// Цвет ключа в этой теме. `None` — это не цвет.
    pub fn window_color(&self, key: &ColorKey) -> Option<Color> {
        let own = self.colors.get(&key.key);
        let own = own.and_then(|paint| self.palette.rgba(*paint));
        if let Some([r, g, b, _]) = own {
            return Some(Color::new(r, g, b));
        }
        let of = |name: &str| self.window_color(color_key(name)?);
        match key.source {
            Source::Same(name) => of(name),
            Source::InkOn(name) => of(name).map(ink),
            Source::Between(from, to, share) => Some(mix(of(from)?, of(to)?, share)),
            source => source.color(&self.palette),
        }
    }
}

impl Source {
    /// Цвет по этой палитре. `None` — это не цвет или цвет другого ключа.
    fn color(self, palette: &Palette) -> Option<Color> {
        match self {
            Self::Blend(blend) => Some(blend.color(palette)),
            Self::Ink(blend) => Some(ink(blend.color(palette))),
            Self::Hue(hue) => Some(vivid(hue)),
            Self::Fixed(color) => Some(color),
            Self::Number(_) | Self::Same(_) | Self::InkOn(_) | Self::Between(..) => None,
        }
    }
}

impl Blend {
    fn color(self, palette: &Palette) -> Color {
        mix(palette.color(self.from), palette.color(self.to), self.share)
    }
}

fn mix(from: Color, to: Color, share: f32) -> Color {
    let channel = |from: u8, to: u8| {
        let (from, to) = (f32::from(from), f32::from(to));
        (from + (to - from) * share).round() as u8
    };
    Color::new(
        channel(from.r, to.r),
        channel(from.g, to.g),
        channel(from.b, to.b),
    )
}

/// Почти чёрный или почти белый: что заметнее на этом фоне.
fn ink(ground: Color) -> Color {
    const DARK: Color = Color::new(0x10, 0x11, 0x13);
    const LIGHT: Color = Color::new(0xff, 0xff, 0xff);
    let contrast = |color: Color| {
        let (a, b) = (luminance(color), luminance(ground));
        // Формула контраста WCAG.
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    };
    match contrast(DARK) >= contrast(LIGHT) {
        true => DARK,
        false => LIGHT,
    }
}

/// Относительная яркость sRGB.
fn luminance(color: Color) -> f32 {
    let linear = |channel: u8| {
        let channel = f32::from(channel) / 255.0;
        match channel <= 0.04045 {
            true => channel / 12.92,
            false => ((channel + 0.055) / 1.055).powf(2.4),
        }
    };
    0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
}

/// Цвет с этим оттенком: линии огибающих и групп должны различаться при любой
/// палитре.
fn vivid(hue: f32) -> Color {
    const SATURATION: f32 = 0.75;
    const LIGHTNESS: f32 = 0.6;
    let strength = SATURATION * LIGHTNESS.min(1.0 - LIGHTNESS);
    let channel = |shift: f32| {
        let place = (shift + hue / 30.0).rem_euclid(12.0);
        let value = LIGHTNESS - strength * (place - 3.0).min(9.0 - place).clamp(-1.0, 1.0);
        (value * 255.0).round() as u8
    };
    Color::new(channel(0.0), channel(8.0), channel(4.0))
}

/// Оттенок группы. Соседние номера далеко друг от друга на цветовом круге.
fn group_hue(number: usize) -> f32 {
    const GOLDEN_ANGLE: f32 = 137.508;
    (number as f32 * GOLDEN_ANGLE).rem_euclid(360.0)
}

fn parse(table: &'static str) -> Option<Vec<ColorKey>> {
    let mut keys = Vec::new();
    let mut area = None;
    for line in table.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(name) = line.strip_prefix('[') {
            area = Some(Area::from_name(name.strip_suffix(']')?)?);
            continue;
        }
        let mut parts = line.split(" | ");
        let (key, source) = parts.next()?.split_once(" = ")?;
        let names = parts.next().zip(parts.next());
        // Ряд одинаковых ключей: `group_[0-63]`.
        let numbers = match key.split_once('[') {
            Some((stem, range)) => {
                let (first, last) = range.strip_suffix(']')?.split_once('-')?;
                let numbers = first.parse::<usize>().ok()?..=last.parse().ok()?;
                numbers
                    .map(|number| (format!("{stem}{number}"), number))
                    .collect()
            }
            None => vec![(key.to_owned(), 0)],
        };
        for (key, number) in numbers {
            let numbered = |name: &str| name.replace("{}", &(number + 1).to_string());
            keys.push(ColorKey {
                key,
                area: area?,
                source: match source {
                    "hue" => Source::Hue(group_hue(number)),
                    source => parse_source(source)?,
                },
                names: names.map(|(russian, english)| (numbered(russian), numbered(english))),
            });
        }
    }
    Some(keys)
}

fn parse_source(text: &'static str) -> Option<Source> {
    if text.starts_with('#') {
        return text.parse().ok().map(Source::Fixed);
    }
    if let Some(number) = text.strip_prefix('=') {
        return number.parse().ok().map(Source::Number);
    }
    match text.split_once(':') {
        Some(("mode", mode)) => {
            let (blend, alpha) = mode.split_once(':')?;
            let mode = Drawmode {
                blend: blend.parse().ok()?,
                alpha: alpha.parse().ok()?,
            };
            Some(Source::Number(mode.to_number()))
        }
        Some(("same", key)) => Some(Source::Same(key)),
        Some(("ink-on", key)) => Some(Source::InkOn(key)),
        Some(("between", path)) => {
            let (from, to, share) = parse_path(path)?;
            Some(Source::Between(from, to, share))
        }
        Some(("hue", hue)) => hue.parse().ok().map(Source::Hue),
        Some(("ink", blend)) => parse_blend(blend).map(Source::Ink),
        _ => parse_blend(text).map(Source::Blend),
    }
}

/// `panel` или `ground>panel:45`.
fn parse_blend(text: &'static str) -> Option<Blend> {
    let Some((from, to, share)) = parse_path(text) else {
        let role = Role::from_name(text)?;
        return Some(Blend {
            from: role,
            to: role,
            share: 0.0,
        });
    };
    Some(Blend {
        from: Role::from_name(from)?,
        to: Role::from_name(to)?,
        share,
    })
}

/// `откуда>куда:процент`.
fn parse_path(text: &'static str) -> Option<(&'static str, &'static str, f32)> {
    let (from, path) = text.split_once('>')?;
    let (to, percent) = path.split_once(':')?;
    Some((from, to, percent.parse::<f32>().ok()? / 100.0))
}
