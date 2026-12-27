//! Подкраска рисунка цветом фона.
//!
//! REAPER сначала рисует картинку, а потом пересчитывает все точки её места,
//! даже те, что видны сквозь прозрачное. Правило снято с REAPER 7.84: оттенок
//! усиливается так, чтобы середина серой шкалы осталась примерно той же
//! яркости, а светлая подкраска ещё и осветляет.

use crate::Rgba;

/// Доля прежнего цвета, которая остаётся при любой подкраске.
const KEPT: f32 = 0.5;
/// Темнее этого цвет подкраски не усиливается.
const DARKEST: f32 = 0.05;
/// Насколько подкраска сдвигает точки к своему оттенку и к своей яркости.
const HUE: f32 = 32.0;
const LIGHT: f32 = 64.0;
/// Яркость подкраски, которая рисунок не осветляет и не затемняет.
const MIDDLE: f32 = 0.5;

/// Пересчёт каждого из трёх цветов: `новый = прежний * scale + shift`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dye {
    pub scale: [f32; 3],
    pub shift: [f32; 3],
}

impl Dye {
    pub fn new([red, green, blue, alpha]: Rgba) -> Self {
        let color = [red, green, blue].map(|part| f32::from(part) / 255.0);
        let share = f32::from(alpha) / 255.0;
        let average = color.iter().sum::<f32>() / 3.0;
        let strength = (1.0 - KEPT) / average.max(DARKEST);
        let light = LIGHT * (average - MIDDLE);
        Self {
            scale: color.map(|part| 1.0 + (KEPT + part * strength - 1.0) * share),
            shift: color.map(|part| ((part - average) * HUE + light) * share),
        }
    }

    pub fn apply(&self, color: [u8; 3]) -> [u8; 3] {
        std::array::from_fn(|at| {
            (f32::from(color[at]) * self.scale[at] + self.shift[at]).clamp(0.0, 255.0) as u8
        })
    }

    /// То же для фильтра `feColorMatrix`.
    pub(crate) fn matrix(&self) -> String {
        let row = |at: usize| {
            let mut cells = ["0"; 4].map(str::to_owned);
            cells[at] = self.scale[at].to_string();
            format!("{} {}", cells.join(" "), self.shift[at] / 255.0)
        };
        format!("{} {} {} 0 0 0 1 0", row(0), row(1), row(2))
    }
}
