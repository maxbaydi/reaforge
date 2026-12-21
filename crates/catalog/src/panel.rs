//! Панели REAPER, которые описывает тема.

use serde::{Deserialize, Serialize};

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

    pub fn is_master(self) -> bool {
        matches!(self, Self::MasterTrack | Self::MasterMixer)
    }
}
