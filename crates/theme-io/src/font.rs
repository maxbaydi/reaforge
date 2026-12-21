//! Шрифты темы. REAPER хранит их структурой Windows `LOGFONTA`, записанной
//! шестнадцатеричными цифрами, с контрольным байтом в конце — на всех системах.

use serde::{Deserialize, Serialize};

/// Насыщенность обычного начертания.
const REGULAR: u16 = 400;

/// Шрифт элементов темы.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Font {
    pub face: String,
    /// Высота букв в пикселях.
    pub size: u16,
    /// Насыщенность: 400 обычный, 500 средний, 700 жирный.
    #[serde(default = "regular")]
    pub weight: u16,
    #[serde(default)]
    pub italic: bool,
}

fn regular() -> u16 {
    REGULAR
}

/// Место, где тема использует шрифт.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FontSlot {
    Label,
    LabelSmall,
    Timeline,
    MediaItem,
    Transport,
    /// Шрифты WALTER: `*.font` ссылается на них номером от 1, а ключи в файле
    /// REAPER считает от нуля. Проверено на REAPER 7.84.
    User(u8),
}

impl FontSlot {
    pub fn key(self) -> String {
        match self {
            Self::Label => "lb_font".into(),
            Self::LabelSmall => "lb_font2".into(),
            Self::Timeline => "tl_font".into(),
            Self::MediaItem => "mi_font".into(),
            Self::Transport => "trans_font".into(),
            Self::User(number) => format!("user_font{}", number.saturating_sub(1)),
        }
    }
}

/// Длина имени шрифта в `LOGFONTA` вместе с завершающим нулём.
const FACE_SIZE: usize = 32;

/// `DEFAULT_CHARSET`, `OUT_STROKE_PRECIS`, `CLIP_STROKE_PRECIS`,
/// `CLEARTYPE_QUALITY`, `VARIABLE_PITCH`.
const RENDERING: [u8; 5] = [1, 3, 2, 5, 2];

impl Font {
    pub fn encode(&self) -> String {
        let mut bytes = Vec::new();
        // Отрицательная высота означает размер букв, а не строки.
        bytes.extend((-i32::from(self.size)).to_le_bytes());
        // Ширина и два угла поворота не используются.
        bytes.extend([0; 12]);
        bytes.extend(i32::from(self.weight).to_le_bytes());
        bytes.extend([u8::from(self.italic), 0, 0]);
        bytes.extend(RENDERING);
        bytes.extend(self.face_bytes());
        let checksum = bytes.iter().fold(0u8, |sum, byte| sum.wrapping_add(*byte));
        bytes.push(checksum);
        bytes.iter().map(|byte| format!("{byte:02X}")).collect()
    }

    /// Имя шрифта, обрезанное по целым символам, с нулями до конца поля.
    fn face_bytes(&self) -> [u8; FACE_SIZE] {
        let mut end = self.face.len().min(FACE_SIZE - 1);
        while !self.face.is_char_boundary(end) {
            end -= 1;
        }
        let mut field = [0; FACE_SIZE];
        field[..end].copy_from_slice(&self.face.as_bytes()[..end]);
        field
    }
}
