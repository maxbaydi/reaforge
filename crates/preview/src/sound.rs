//! Записи-примеры для холста: волны клипов и линия огибающей.
//!
//! REAPER рисует их сам, а тема только красит. Чтобы цвет можно было выбрать на
//! глаз, пример должен быть похож на настоящую запись. Он всегда один и тот же:
//! холст не мелькает от правок.

use std::f32::consts::PI;
use std::fmt::Write;

/// Высота рисунка; ширина — по единице на столбец волны.
const HEIGHT: f32 = 100.0;

/// Чья это запись.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice {
    /// Удары, которые быстро затухают.
    Drums,
    /// Протяжные ноты.
    Bass,
    /// Слова и паузы между фразами.
    Vocals,
}

/// Размах волны в одном столбце, 0…1 вверх и вниз от середины.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Peak {
    pub up: f32,
    pub down: f32,
}

/// Волна записи по каналам. `take` — номер дубля: у каждого своя волна.
pub fn peaks(voice: Voice, take: u32, columns: usize) -> Vec<Vec<Peak>> {
    let loudness = voice.loudness(take, columns);
    let channel = |number: u32| {
        let mut dice = Dice::new(take, number + 1);
        let mut rough = |level: f32| level * (1.0 - voice.roughness() * dice.roll());
        let peak = |level: &f32| Peak {
            up: rough(*level),
            down: rough(*level),
        };
        loudness.iter().map(peak).collect()
    };
    (0..voice.channels()).map(channel).collect()
}

/// Сколько нот в клипе MIDI и сколько высот у них бывает.
const NOTES: usize = 16;
const PITCHES: f32 = 12.0;
/// Толщина ноты и поля сверху и снизу, в долях высоты клипа из ста.
const NOTE_HEIGHT: f32 = 5.0;
const NOTE_MARGIN: f32 = 14.0;
/// Какую часть своего шага нота звучит.
const NOTE_LENGTH: f32 = 0.82;

/// Ноты клипа MIDI в поле «столбцы × 100». REAPER рисует их полосками: чем выше
/// нота, тем выше полоска.
pub fn notes(take: u32, columns: usize) -> String {
    let step = columns as f32 / NOTES as f32;
    let mut dice = Dice::new(take, 0);
    // Мелодия ходит рядом с прошлой нотой, а не скачет по всей высоте.
    let mut pitch = PITCHES / 2.0;
    let mut path = String::new();
    for index in 0..NOTES {
        if columns == 0 {
            break;
        }
        pitch = (pitch + dice.within(-3.0, 3.0))
            .round()
            .clamp(0.0, PITCHES - 1.0);
        let room = HEIGHT - NOTE_MARGIN * 2.0 - NOTE_HEIGHT;
        let top = NOTE_MARGIN + room * (1.0 - pitch / (PITCHES - 1.0));
        let (left, width) = (index as f32 * step, step * NOTE_LENGTH);
        // Запись в строку не бывает неудачной.
        let _ = write!(
            path,
            "M{left:.1} {top:.1}h{width:.1}v{NOTE_HEIGHT:.1}h-{width:.1}z"
        );
    }
    path
}

/// Контур волны в поле «столбцы × 100»: каналы друг под другом.
pub fn outline(channels: &[Vec<Peak>]) -> String {
    let half = HEIGHT / channels.len() as f32 / 2.0;
    let mut path = String::new();
    for (index, channel) in channels.iter().enumerate() {
        let (Some(first), Some(last)) = (channel.first(), channel.last()) else {
            continue;
        };
        let middle = half * (index * 2 + 1) as f32;
        let end = channel.len();
        let (above, below) = (
            |peak: &Peak| middle - peak.up * half,
            |peak: &Peak| middle + peak.down * half,
        );
        // Запись в строку не бывает неудачной.
        let _ = write!(path, "M0 {:.1}", above(first));
        for (column, peak) in channel.iter().enumerate() {
            let _ = write!(path, "L{column}.5 {:.1}", above(peak));
        }
        let _ = write!(path, "L{end} {:.1}L{end} {:.1}", above(last), below(last));
        for (column, peak) in channel.iter().enumerate().rev() {
            let _ = write!(path, "L{column}.5 {:.1}", below(peak));
        }
        let _ = write!(path, "L0 {:.1}Z", below(first));
    }
    path
}

/// Контур выпрямленной волны, как REAPER рисует её с «Rectify peaks»: каждый
/// канал растёт от своей нижней линии на всю высоту канала.
pub fn rectified(channels: &[Vec<Peak>]) -> String {
    let height = HEIGHT / channels.len() as f32;
    let mut path = String::new();
    for (index, channel) in channels.iter().enumerate() {
        if channel.is_empty() {
            continue;
        }
        let bottom = height * (index + 1) as f32;
        let end = channel.len();
        // Запись в строку не бывает неудачной.
        let _ = write!(path, "M0 {bottom:.1}");
        for (column, peak) in channel.iter().enumerate() {
            let level = peak.up.max(peak.down);
            let _ = write!(path, "L{column}.5 {:.1}", bottom - level * height);
        }
        let _ = write!(path, "L{end} {bottom:.1}Z");
    }
    path
}

impl Voice {
    fn channels(self) -> u32 {
        match self {
            Self::Drums => 2,
            Self::Bass | Self::Vocals => 1,
        }
    }

    /// Насколько соседние столбцы отличаются друг от друга.
    fn roughness(self) -> f32 {
        match self {
            Self::Drums => 0.3,
            Self::Bass => 0.35,
            Self::Vocals => 0.45,
        }
    }

    /// Громкость по столбцам. Длинная запись продолжает короткую.
    fn loudness(self, take: u32, columns: usize) -> Vec<f32> {
        let mut dice = Dice::new(take, 0);
        let mut levels = Vec::with_capacity(columns);
        while levels.len() < columns {
            match self {
                Self::Drums => beat(&mut dice, &mut levels),
                Self::Bass => note(&mut dice, &mut levels),
                Self::Vocals => phrase(&mut dice, &mut levels),
            }
        }
        levels.truncate(columns);
        levels
    }
}

/// Удар — то бочка, то малый барабан — и хай-хэт на слабую долю.
fn beat(dice: &mut Dice, levels: &mut Vec<f32>) {
    const LENGTH: usize = 28;
    const HALF: usize = LENGTH / 2;
    let is_kick = (levels.len() / LENGTH).is_multiple_of(2);
    let (strength, decay) = match is_kick {
        true => (dice.within(0.88, 1.0), 6.0),
        false => (dice.within(0.72, 0.9), 4.5),
    };
    let hat = dice.within(0.2, 0.4);
    levels.extend((0..LENGTH).map(|at| {
        let hit = strength * (-(at as f32) / decay).exp();
        let hat = match at.checked_sub(HALF) {
            Some(at) => hat * (-(at as f32) / 2.5).exp(),
            None => 0.0,
        };
        hit.max(hat)
    }));
}

/// Нота баса: щипок, долгое звучание, короткое глушение.
fn note(dice: &mut Dice, levels: &mut Vec<f32>) {
    const RELEASE: usize = 2;
    let length = dice.within(18.0, 44.0) as usize;
    let strength = dice.within(0.62, 0.95);
    levels.extend((0..length).map(|at| {
        let ring = 0.62 + 0.38 * (-(at as f32) / 10.0).exp();
        let muted = if at + RELEASE >= length { 0.35 } else { 1.0 };
        strength * ring * muted
    }));
}

/// Фраза: несколько слогов разной громкости и вдох после них.
fn phrase(dice: &mut Dice, levels: &mut Vec<f32>) {
    const HUSH: f32 = 0.16;
    let syllables = dice.within(3.0, 7.0) as usize;
    for _ in 0..syllables {
        let length = dice.within(6.0, 17.0) as usize;
        let strength = dice.within(0.4, 1.0);
        levels.extend((0..length).map(|at| {
            let swell = (PI * (at as f32 + 0.5) / length as f32).sin().sqrt();
            HUSH + (strength - HUSH) * swell
        }));
    }
    let breath = dice.within(9.0, 24.0) as usize;
    levels.extend((0..breath).map(|_| dice.within(0.01, 0.05)));
}

/// Случайные числа, одинаковые при каждом запуске: SplitMix64.
struct Dice(u64);

impl Dice {
    fn new(take: u32, stream: u32) -> Self {
        Self(u64::from(take) << 32 | u64::from(stream))
    }

    /// Число от нуля до единицы, не включая её.
    fn roll(&mut self) -> f32 {
        const PRECISION: u32 = f32::MANTISSA_DIGITS;
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ mixed >> 30).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ mixed >> 27).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^= mixed >> 31;
        (mixed >> (u64::BITS - PRECISION)) as f32 / (1_u64 << PRECISION) as f32
    }

    fn within(&mut self, from: f32, to: f32) -> f32 {
        from + (to - from) * self.roll()
    }
}

/// Линия огибающей по точкам в поле 100 × 100.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Curve(pub &'static [(f32, f32)]);

impl Curve {
    pub fn line(&self) -> String {
        let mut path = String::new();
        for (index, (x, y)) in self.0.iter().enumerate() {
            let command = if index == 0 { 'M' } else { 'L' };
            let _ = write!(path, "{command}{x} {y}");
        }
        path
    }

    /// Всё под линией: REAPER заливает его бледнее.
    pub fn area(&self) -> String {
        let (Some((first, _)), Some((last, _))) = (self.0.first(), self.0.last()) else {
            return String::new();
        };
        format!("{}L{last} {HEIGHT}L{first} {HEIGHT}Z", self.line())
    }

    /// Точки штрихами нулевой длины: круглый конец штриха остаётся кругом, как бы
    /// ни растянули рисунок.
    pub fn dots(&self) -> String {
        let dots = self.0.iter().map(|(x, y)| format!("M{x} {y}h0"));
        dots.collect()
    }
}
