//! Панели REAPER, которые описывает тема.

use serde::{Deserialize, Serialize};

use crate::Axis;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Panel {
    Track,
    Mixer,
    MasterTrack,
    MasterMixer,
    Envelope,
    Transport,
}

impl Panel {
    pub const ALL: [Self; 6] = [
        Self::Track,
        Self::Mixer,
        Self::MasterTrack,
        Self::MasterMixer,
        Self::Envelope,
        Self::Transport,
    ];

    /// Начало имён WALTER: `tcp` в `tcp.mute`.
    pub fn prefix(self) -> &'static str {
        match self {
            Self::Track => "tcp",
            Self::Mixer => "mcp",
            Self::MasterTrack => "master.tcp",
            Self::MasterMixer => "master.mcp",
            Self::Envelope => "envcp",
            Self::Transport => "trans",
        }
    }

    /// Панель трека или мастера: с громкостью, панорамой и эффектами.
    pub fn is_track(self) -> bool {
        !matches!(self, Self::Envelope | Self::Transport)
    }

    /// Вдоль какой оси фейдер может тянуть за движком заливку. REAPER рисует её
    /// поверх всего до края окна. У треков по сторонам окно кончается, а сверху и
    /// снизу лежат соседние треки; у полос микшера наоборот.
    pub fn fill_axis(self) -> Axis {
        match self {
            Self::Mixer | Self::MasterMixer => Axis::Vertical,
            _ => Axis::Horizontal,
        }
    }

    pub fn is_master(self) -> bool {
        matches!(self, Self::MasterTrack | Self::MasterMixer)
    }
}
