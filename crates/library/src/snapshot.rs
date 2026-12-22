//! Палитра со снимка чужой программы.
//!
//! Фоны узнаются по площади и яркости, сигнальные цвета — по оттенку. Что
//! найдено неверно, поправляет человек: он видит снимок, а программа — нет.

use std::collections::BTreeMap;

use project::{Palette, Role};
use theme_io::Color;

/// Цвет в OKLab: равные расстояния в нём глаз видит как равные.
#[derive(Clone, Copy, Debug)]
struct Lab {
    light: f32,
    a: f32,
    b: f32,
}

impl Lab {
    fn of([r, g, b]: [u8; 3]) -> Self {
        let linear = |channel: u8| {
            let value = f32::from(channel) / 255.0;
            match value <= 0.040_45 {
                true => value / 12.92,
                false => ((value + 0.055) / 1.055).powf(2.4),
            }
        };
        let (r, g, b) = (linear(r), linear(g), linear(b));
        let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
        let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
        let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
        Self {
            light: 0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
            a: 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
            b: 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
        }
    }

    fn color(self) -> Color {
        let Self { light, a, b } = self;
        let l = (light + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
        let m = (light - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
        let s = (light - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
        let channel = |value: f32| {
            let value = value.clamp(0.0, 1.0);
            let value = match value <= 0.003_130_8 {
                true => value * 12.92,
                false => 1.055 * value.powf(1.0 / 2.4) - 0.055,
            };
            (value * 255.0).round() as u8
        };
        Color::new(
            channel(4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s),
            channel(-1.268_438 * l + 2.609_757_4 * m - 0.341_319_4 * s),
            channel(-0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s),
        )
    }

    /// Насыщенность.
    fn chroma(self) -> f32 {
        self.a.hypot(self.b)
    }

    /// Оттенок в градусах.
    fn hue(self) -> f32 {
        self.b.atan2(self.a).to_degrees().rem_euclid(360.0)
    }

    fn distance(self, other: Self) -> f32 {
        let color = (self.a - other.a).hypot(self.b - other.b);
        color.hypot(self.light - other.light)
    }
}

/// Цвет снимка и доля точек, которые им закрашены.
#[derive(Clone, Copy, Debug)]
struct Spot {
    color: Color,
    lab: Lab,
    share: f32,
}

/// Столько младших разрядов канала не различают цвета: так сжатие снимка не
/// превращает один цвет в десятки.
const NOISE_BITS: u8 = 3;
/// Ближе этого два цвета считаются одним.
const SAME: f32 = 0.018;
/// Цвета с насыщенностью меньше этой — серые: фоны и текст.
const GRAY: f32 = 0.04;
/// Насыщенность, с которой цвет годится для кнопки или лампы.
const VIVID: f32 = 0.07;

/// Цвета снимка от самого частого к самому редкому.
fn spots(pixels: &[[u8; 3]]) -> Vec<Spot> {
    // Точки одной ячейки: сколько каждого цвета.
    let mut cells: BTreeMap<[u8; 3], BTreeMap<[u8; 3], usize>> = BTreeMap::new();
    for pixel in pixels {
        let cell = pixel.map(|channel| channel >> NOISE_BITS);
        *cells.entry(cell).or_default().entry(*pixel).or_default() += 1;
    }
    let mut found: Vec<([u8; 3], usize)> = cells
        .into_values()
        .filter_map(|colors| {
            let count = colors.values().sum();
            // Ячейку представляет настоящий цвет снимка, а не среднее.
            let (color, _) = colors.into_iter().max_by_key(|(_, count)| *count)?;
            Some((color, count))
        })
        .collect();
    found.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    let mut spots: Vec<Spot> = Vec::new();
    for (color, count) in found {
        let lab = Lab::of(color);
        let share = count as f32 / pixels.len() as f32;
        match spots
            .iter_mut()
            .find(|known| known.lab.distance(lab) < SAME)
        {
            Some(known) => known.share += share,
            None => {
                let [r, g, b] = color;
                let color = Color::new(r, g, b);
                spots.push(Spot { color, lab, share });
            }
        }
    }
    spots.sort_by(|a, b| b.share.total_cmp(&a.share));
    spots
}

/// Насколько фон светлее основы в тёмной теме. В светлой — наоборот.
const GROUNDS: [(Role, f32); 7] = [
    (Role::Panel, 0.04),
    (Role::PanelRaised, 0.085),
    (Role::PanelSunken, -0.05),
    (Role::Field, -0.09),
    (Role::Line, -0.07),
    (Role::Selected, 0.12),
    (Role::Control, 0.17),
];
/// Насколько цвет снимка может отличаться от ожидаемой яркости фона.
const NEAR_GROUND: f32 = 0.02;

/// Где искать текст: его яркость в тёмной теме и в светлой.
const TEXTS: [(Role, f32, f32); 3] = [
    (Role::Text, 0.92, 0.24),
    (Role::TextQuiet, 0.72, 0.48),
    (Role::TextBright, 1.0, 0.12),
];
const NEAR_TEXT: f32 = 0.08;

/// Оттенки сигнальных цветов, принятые в программах для музыки.
const SIGNALS: [(Role, f32); 6] = [
    (Role::Record, 22.0),
    (Role::Mute, 40.0),
    (Role::Solo, 92.0),
    (Role::Automation, 142.0),
    (Role::Monitor, 212.0),
    (Role::Effects, 256.0),
];
const NEAR_HUE: f32 = 14.0;
/// Больше этой доли снимка занимают только клипы и дорожки, а не кнопки.
const WIDE: f32 = 0.02;

/// Подбирает палитру по точкам снимка. Чего на снимке нет, остаётся как в `base`,
/// а недостающие фоны строятся вокруг основного. `None` — снимок пуст.
pub fn palette_of(pixels: &[[u8; 3]], base: &Palette) -> Option<Palette> {
    let spots = spots(pixels);
    let is_gray = |spot: &&Spot| spot.lab.chroma() < GRAY;
    let ground = *spots.iter().find(is_gray).or(spots.first())?;
    let mut palette = base.clone();
    palette.set(Role::Ground, ground.color);

    let is_dark = ground.lab.light < 0.6;
    let side = if is_dark { 1.0 } else { -1.0 };
    let grays: Vec<&Spot> = spots.iter().filter(is_gray).collect();
    let mut taken = vec![ground.color];
    for (role, shift) in GROUNDS {
        let light = ground.lab.light + shift * side;
        // Из похожих по яркости фон тот, которого на снимке больше.
        let mut near = grays.iter().filter(|spot| {
            (spot.lab.light - light).abs() < NEAR_GROUND && !taken.contains(&spot.color)
        });
        let color = match near.next() {
            Some(spot) => spot.color,
            None => Lab {
                light: light.clamp(0.0, 1.0),
                ..ground.lab
            }
            .color(),
        };
        taken.push(color);
        palette.set(role, color);
    }
    for (role, on_dark, on_light) in TEXTS {
        let light = if is_dark { on_dark } else { on_light };
        let distance = |spot: &&&Spot| (spot.lab.light - light).abs();
        let near = grays.iter().filter(|spot| distance(spot) < NEAR_TEXT);
        // У текста мало точек, и важнее попасть в яркость.
        let near = near.min_by(|a, b| distance(a).total_cmp(&distance(b)));
        let made = || Lab {
            light,
            a: 0.0,
            b: 0.0,
        };
        palette.set(role, near.map_or_else(|| made().color(), |spot| spot.color));
    }

    let vivid = spots.iter().filter(|spot| spot.lab.chroma() >= VIVID);
    let vivid: Vec<&Spot> = vivid.collect();
    let weight = |spot: &Spot| spot.lab.chroma() * spot.share.sqrt();
    let best = |fits: &dyn Fn(&Spot) -> bool| {
        let fitting = vivid.iter().filter(|spot| fits(spot));
        fitting.max_by(|a, b| weight(a).total_cmp(&weight(b)))
    };
    for (role, hue) in SIGNALS {
        let is_near = |spot: &Spot| {
            let away = (spot.lab.hue() - hue).abs();
            away.min(360.0 - away) < NEAR_HUE
        };
        let small = best(&|spot| spot.share < WIDE && is_near(spot));
        if let Some(spot) = small.or_else(|| best(&is_near)) {
            palette.set(role, spot.color);
        }
    }
    if let Some(spot) = best(&|spot| spot.share < WIDE) {
        palette.set(Role::Accent, spot.color);
    }
    Some(palette)
}
