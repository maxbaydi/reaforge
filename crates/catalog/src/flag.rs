//! Состояния трека, огибающей и транспорта, от которых зависит раскладка.

use serde::{Deserialize, Serialize};

use crate::Panel;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Flag {
    Selected,
    Armed,
    /// Трек — папка.
    Folder,
    /// Последний трек папки.
    FolderEnd,
    /// Трек лежит в папке.
    InFolder,
    /// Пользователь назначил треку цвет.
    Colored,
    /// Режим панорамы, в котором действует ширина.
    WidePan,
    HasEffects,
    HasParameters,
    HasSends,
    MixerVisible,
    /// Огибающая параметра эффекта: у неё есть модуляция и обучение.
    EffectEnvelope,
    Docked,
    Centered,
    /// Пользователь включил показ скорости воспроизведения.
    RateShown,
    /// Пользователь включил показ размера такта.
    SignatureShown,
}

/// Сравнение, которое понимает и WALTER, и редактор.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Operator {
    #[serde(rename = "<")]
    Less,
    #[serde(rename = "<=")]
    LessEqual,
    #[serde(rename = ">")]
    Greater,
    #[serde(rename = ">=")]
    GreaterEqual,
    #[serde(rename = "==")]
    Equal,
    #[serde(rename = "!=")]
    NotEqual,
    /// Есть общий бит. В правилах темы не используется, только в состояниях.
    #[serde(skip)]
    AnyBit,
}

impl Operator {
    pub fn sign(self) -> &'static str {
        match self {
            Self::Less => "<",
            Self::LessEqual => "<=",
            Self::Greater => ">",
            Self::GreaterEqual => ">=",
            Self::Equal => "==",
            Self::NotEqual => "!=",
            Self::AnyBit => "&",
        }
    }

    pub fn holds(self, left: f32, right: f32) -> bool {
        match self {
            Self::Less => left < right,
            Self::LessEqual => left <= right,
            Self::Greater => left > right,
            Self::GreaterEqual => left >= right,
            Self::Equal => left == right,
            Self::NotEqual => left != right,
            Self::AnyBit => (left as i64) & (right as i64) != 0,
        }
    }
}

/// Проверка состояния через переменную WALTER.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Test {
    pub variable: &'static str,
    pub operator: Operator,
    pub value: f32,
}

impl Test {
    /// Значение переменной, при котором состояние включено.
    pub fn enabled(&self) -> f32 {
        match self.operator {
            Operator::Less => self.value - 1.0,
            Operator::Greater | Operator::NotEqual => self.value + 1.0,
            _ => self.value,
        }
    }
}

/// `trackpanmode`: с пятого режима у трека есть ширина.
const FIRST_WIDE_PAN_MODE: f32 = 5.0;
/// `envcp_type` огибающей параметра эффекта.
const EFFECT_ENVELOPE: f32 = 4.0;
/// Биты `trans_flags`.
const RATE_BIT: f32 = 2.0;
const SIGNATURE_BIT: f32 = 4.0;

impl Flag {
    pub const ALL: [Self; 16] = [
        Self::Selected,
        Self::Armed,
        Self::Folder,
        Self::FolderEnd,
        Self::InFolder,
        Self::Colored,
        Self::WidePan,
        Self::HasEffects,
        Self::HasParameters,
        Self::HasSends,
        Self::MixerVisible,
        Self::EffectEnvelope,
        Self::Docked,
        Self::Centered,
        Self::RateShown,
        Self::SignatureShown,
    ];

    /// Как проверить состояние на панели. `None` — на ней его не бывает.
    pub fn test(self, panel: Panel) -> Option<Test> {
        use Operator::{AnyBit, Equal, GreaterEqual, Less, NotEqual};
        let ordinary = panel.is_track() && !panel.is_master();
        let (available, variable, operator, value) = match self {
            Self::Selected if panel == Panel::Envelope => (true, "env_selected", NotEqual, 0.0),
            Self::Selected => (panel.is_track(), "track_selected", NotEqual, 0.0),
            Self::Armed => (ordinary, "recarm", NotEqual, 0.0),
            Self::Folder => (ordinary, "folderstate", Equal, 1.0),
            Self::FolderEnd => (ordinary, "folderstate", Less, 0.0),
            Self::InFolder => (ordinary, "folderdepth", GreaterEqual, 1.0),
            Self::Colored => (panel.is_track(), "trackcolor_valid", NotEqual, 0.0),
            Self::WidePan => (
                panel.is_track(),
                "trackpanmode",
                GreaterEqual,
                FIRST_WIDE_PAN_MODE,
            ),
            Self::HasEffects => (panel.is_track(), "fx_cnt", GreaterEqual, 1.0),
            Self::HasParameters => (panel.is_track(), "fx_parm_cnt", GreaterEqual, 1.0),
            Self::HasSends => (panel.is_track(), "send_cnt", GreaterEqual, 1.0),
            Self::MixerVisible => (panel.is_track(), "mixer_visible", NotEqual, 0.0),
            Self::EffectEnvelope => (
                panel == Panel::Envelope,
                "envcp_type",
                Equal,
                EFFECT_ENVELOPE,
            ),
            Self::Docked => (panel == Panel::Transport, "trans_docked", NotEqual, 0.0),
            Self::Centered => (panel == Panel::Transport, "trans_center", NotEqual, 0.0),
            Self::RateShown => (panel == Panel::Transport, "trans_flags", AnyBit, RATE_BIT),
            Self::SignatureShown => (
                panel == Panel::Transport,
                "trans_flags",
                AnyBit,
                SIGNATURE_BIT,
            ),
        };
        available.then_some(Test {
            variable,
            operator,
            value,
        })
    }
}
