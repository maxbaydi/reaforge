//! Окружение расчёта: размер панели и состояние трека.

use std::collections::HashMap;

/// Значения, которые REAPER подставляет в программу. Незаданные равны нулю,
/// параметры темы — своему значению по умолчанию.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Env {
    values: HashMap<String, f32>,
}

/// Обычный невыделенный стереотрек без записи, REAPER 7.84, масштаб 100 %.
/// Остальные переменные REAPER для такого трека равны нулю.
const PLAIN_TRACK: [(&str, f32); 9] = [
    ("trackpanmode", 3.0),
    ("tracknch", 2.0),
    ("trackidx", 1.0),
    ("ntracks", 1.0),
    ("mixer_visible", 1.0),
    ("tcp_sends_enabled", 1.0),
    ("tcp_fxlist_enabled", 1.0),
    // Темы сравнивают версию как целое: `reaper_version<700`.
    ("reaper_version", 784.0),
    // Договорённость тем: множитель масштаба, 1 = 100 %.
    ("Scale", 1.0),
];

impl Env {
    pub fn new() -> Self {
        Self::default()
    }

    /// Панель `width`×`height` с обычным треком.
    pub fn reaper(width: f32, height: f32) -> Self {
        let mut env = Self::new().with("w", width).with("h", height);
        for (name, value) in PLAIN_TRACK {
            env.set(name, value);
        }
        env
    }

    #[must_use]
    pub fn with(mut self, name: &str, value: f32) -> Self {
        self.set(name, value);
        self
    }

    pub fn set(&mut self, name: &str, value: f32) {
        self.values.insert(name.to_owned(), value);
    }

    pub fn get(&self, name: &str) -> Option<f32> {
        self.values.get(name).copied()
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = (&str, f32)> {
        self.values
            .iter()
            .map(|(name, value)| (name.as_str(), *value))
    }
}
