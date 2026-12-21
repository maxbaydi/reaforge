//! Масштабы экрана, для которых тема держит отдельные макеты.

/// Масштаб экрана. REAPER выбирает его сам по настройке системы.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Scale {
    #[default]
    Normal,
    Large,
    Double,
}

impl Scale {
    pub const ALL: [Self; 3] = [Self::Normal, Self::Large, Self::Double];

    pub fn factor(self) -> f32 {
        match self {
            Self::Normal => 1.0,
            Self::Large => 1.5,
            Self::Double => 2.0,
        }
    }

    /// Масштаб в процентах; он же — имя папки картинок.
    pub fn percent(self) -> u32 {
        match self {
            Self::Normal => 100,
            Self::Large => 150,
            Self::Double => 200,
        }
    }

    /// С какого масштаба экрана, в процентах, действует этот. Границы — как у
    /// стандартной темы REAPER 7.
    pub fn starts_above(self) -> u32 {
        match self {
            Self::Normal => 0,
            Self::Large => 134,
            Self::Double => 174,
        }
    }

    /// Имя макета темы для этого масштаба. Пустое имя — основной вид.
    pub fn layout_name(self, layout: &str) -> String {
        match self {
            Self::Normal => layout.to_owned(),
            _ => format!("{layout} {}%", self.percent())
                .trim_start()
                .to_owned(),
        }
    }
}
