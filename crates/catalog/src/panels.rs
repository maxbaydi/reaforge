//! Состав панелей: элементы и их картинки.

use crate::images::*;
use crate::{Element, Image, Kind, Panel};

const fn element(id: &'static str, kind: Kind, images: &'static [Image]) -> Element {
    Element { id, kind, images }
}

const TRACK: &[Element] = &[
    element(
        "trackidx",
        Kind::Text,
        &[
            image("normal", "tcp_idxbg"),
            image("selected", "tcp_idxbg_sel"),
        ],
    ),
    element("label", Kind::Text, &[image("normal", "tcp_namebg")]),
    element("folder", Kind::Button, TRACK_FOLDER),
    element("foldercomp", Kind::Button, FOLDER_SIZE),
    element("recarm", Kind::Button, TRACK_ARM),
    element("recmon", Kind::Button, TRACK_MONITOR),
    element("recmode", Kind::Button, TRACK_RECORD_MODE),
    element("recinput", Kind::Text, &[image("normal", "tcp_recinput")]),
    element("mute", Kind::Button, TRACK_MUTE),
    element("solo", Kind::Button, TRACK_SOLO),
    element("phase", Kind::Button, TRACK_PHASE),
    element("io", Kind::Button, TRACK_IO),
    element("env", Kind::Button, TRACK_ENV),
    element("fx", Kind::Button, TRACK_FX),
    element("fxbyp", Kind::Button, FX_BYPASS),
    element("fxin", Kind::Button, TRACK_INPUT_FX),
    element("volume", Kind::Fader, TRACK_VOLUME),
    element("pan", Kind::Fader, TRACK_PAN),
    element("width", Kind::Fader, TRACK_WIDTH),
    element(
        "volume.label",
        Kind::Text,
        &[image("normal", "tcp_vol_label")],
    ),
    element("pan.label", Kind::Text, &[image("normal", "tcp_pan_label")]),
    element(
        "width.label",
        Kind::Text,
        &[image("normal", "tcp_wid_label")],
    ),
    element("meter", Kind::TrackMeter, TRACK_METER),
    element(
        "infoblock",
        Kind::Text,
        &[image("normal", "tcp_infoblock_bg")],
    ),
    element("fxlist", Kind::List, TRACK_FX_LIST),
    element("sendlist", Kind::List, TRACK_SEND_LIST),
    element("fxparm", Kind::ParameterList, TRACK_PARAMETERS),
    element("fxembed", Kind::Area, &[]),
    element("fxembedheader", Kind::Tint, &[]),
];

const MIXER: &[Element] = &[
    element(
        "trackidx",
        Kind::Text,
        &[
            image("normal", "mcp_idxbg"),
            image("selected", "mcp_idxbg_sel"),
        ],
    ),
    element("label", Kind::Text, &[image("normal", "mcp_namebg")]),
    element("folder", Kind::Button, MIXER_FOLDER),
    element("recarm", Kind::Button, MIXER_ARM),
    element("recmon", Kind::Button, MIXER_MONITOR),
    element("recmode", Kind::Button, MIXER_RECORD_MODE),
    element("recinput", Kind::Text, &[image("normal", "mcp_recinput")]),
    element("mute", Kind::Button, MIXER_MUTE),
    element("solo", Kind::Button, MIXER_SOLO),
    element("phase", Kind::Button, MIXER_PHASE),
    element("io", Kind::Button, MIXER_IO),
    element("env", Kind::Button, MIXER_ENV),
    element("fx", Kind::Button, MIXER_FX),
    element("fxbyp", Kind::Button, FX_BYPASS),
    element("fxin", Kind::Button, MIXER_INPUT_FX),
    element("volume", Kind::Fader, MIXER_VOLUME),
    element("pan", Kind::Fader, MIXER_PAN),
    element("width", Kind::Fader, MIXER_WIDTH),
    element(
        "volume.label",
        Kind::Text,
        &[image("normal", "mcp_vol_label")],
    ),
    element("pan.label", Kind::Text, &[image("normal", "mcp_pan_label")]),
    element(
        "width.label",
        Kind::Text,
        &[image("normal", "mcp_wid_label")],
    ),
    element("meter", Kind::TrackMeter, MIXER_METER),
    element(
        "extmixer.position",
        Kind::Area,
        &[
            image("normal", "mcp_extmixbg"),
            image("selected", "mcp_extmixbgsel"),
        ],
    ),
    element("fxlist", Kind::InnerList, MIXER_FX_LIST),
    element("sendlist", Kind::InnerList, MIXER_SEND_LIST),
    element("fxparm", Kind::InnerList, MIXER_PARAMETERS),
];

const MASTER_TRACK: &[Element] = &[
    element(
        "label",
        Kind::Text,
        &[
            image("normal", "tcp_main_namebg"),
            image("selected", "tcp_main_namebg_sel"),
        ],
    ),
    element("mute", Kind::Button, TRACK_MUTE),
    element("solo", Kind::Button, TRACK_SOLO),
    element("mono", Kind::Button, TRACK_MONO),
    element("io", Kind::Button, &[image("normal", "master_tcp_io")]),
    element("env", Kind::Button, TRACK_ENV),
    element("fx", Kind::Button, TRACK_FX),
    element("fxbyp", Kind::Button, FX_BYPASS),
    element("volume", Kind::Fader, TRACK_VOLUME),
    element("pan", Kind::Fader, TRACK_PAN),
    element("width", Kind::Fader, TRACK_WIDTH),
    element(
        "volume.label",
        Kind::Text,
        &[image("normal", "tcp_master_vol_label")],
    ),
    element(
        "pan.label",
        Kind::Text,
        &[image("normal", "tcp_master_pan_label")],
    ),
    element(
        "width.label",
        Kind::Text,
        &[image("normal", "tcp_master_wid_label")],
    ),
    element("meter", Kind::MasterMeter, TRACK_METER),
    element("fxlist", Kind::List, MASTER_TRACK_FX_LIST),
    element("sendlist", Kind::List, MASTER_TRACK_SEND_LIST),
    element("fxparm", Kind::ParameterList, TRACK_PARAMETERS),
    element("fxembed", Kind::Area, &[]),
    element("fxembedheader", Kind::Tint, &[]),
];

const MASTER_MIXER: &[Element] = &[
    element(
        "label",
        Kind::Text,
        &[
            image("normal", "mcp_main_namebg"),
            image("selected", "mcp_main_namebg_sel"),
        ],
    ),
    element("menubutton", Kind::Button, &[image("normal", "mixer_menu")]),
    element("mute", Kind::Button, MIXER_MUTE),
    element("solo", Kind::Button, MIXER_SOLO),
    element("mono", Kind::Button, MIXER_MONO),
    element("io", Kind::Button, &[image("normal", "master_mcp_io")]),
    element("env", Kind::Button, MIXER_ENV),
    element("fx", Kind::Button, MIXER_FX),
    element("fxbyp", Kind::Button, FX_BYPASS),
    element("volume", Kind::Fader, MASTER_MIXER_VOLUME),
    element("pan", Kind::Fader, MIXER_PAN),
    element("width", Kind::Fader, MIXER_WIDTH),
    element(
        "volume.label",
        Kind::Text,
        &[image("normal", "mcp_master_vol_label")],
    ),
    element(
        "pan.label",
        Kind::Text,
        &[image("normal", "mcp_master_pan_label")],
    ),
    element(
        "width.label",
        Kind::Text,
        &[image("normal", "mcp_master_wid_label")],
    ),
    element("meter", Kind::MasterMixerMeter, MASTER_MIXER_METER),
    element(
        "extmixer.position",
        Kind::Area,
        &[
            image("normal", "mcp_mainextmixbg"),
            image("selected", "mcp_mainextmixbgsel"),
        ],
    ),
    element("fxlist", Kind::InnerList, MASTER_MIXER_FX_LIST),
    element("sendlist", Kind::InnerList, MASTER_MIXER_SEND_LIST),
    element("fxparm", Kind::InnerList, MIXER_PARAMETERS),
];

const ENVELOPE: &[Element] = &[
    element("label", Kind::Text, &[image("normal", "envcp_namebg")]),
    element(
        "arm",
        Kind::Button,
        &[image("off", "envcp_arm_off"), image("on", "envcp_arm_on")],
    ),
    element(
        "bypass",
        Kind::Button,
        &[
            image("off", "envcp_bypass_off"),
            image("on", "envcp_bypass_on"),
        ],
    ),
    element("hide", Kind::Button, &[image("normal", "envcp_hide")]),
    element(
        "learn",
        Kind::Button,
        &[image("off", "envcp_learn"), image("on", "envcp_learn_on")],
    ),
    element(
        "mod",
        Kind::Button,
        &[
            image("off", "envcp_parammod"),
            image("on", "envcp_parammod_on"),
        ],
    ),
    element("fader", Kind::Fader, ENVELOPE_FADER),
    element("value", Kind::Text, &[]),
];

const TRANSPORT: &[Element] = &[
    element("rew", Kind::Button, &[image("normal", "transport_home")]),
    element("fwd", Kind::Button, &[image("normal", "transport_end")]),
    element("stop", Kind::Button, &[image("normal", "transport_stop")]),
    element(
        "play",
        Kind::Button,
        &[
            image("off", "transport_play"),
            image("on", "transport_play_on"),
            image("sync", "transport_play_sync"),
            image("sync-on", "transport_play_sync_on"),
        ],
    ),
    element(
        "pause",
        Kind::Button,
        &[
            image("off", "transport_pause"),
            image("on", "transport_pause_on"),
        ],
    ),
    element(
        "rec",
        Kind::Button,
        &[
            image("off", "transport_record"),
            image("on", "transport_record_on"),
            image("item", "transport_record_item"),
            image("item-on", "transport_record_item_on"),
            image("loop", "transport_record_loop"),
            image("loop-on", "transport_record_loop_on"),
        ],
    ),
    element(
        "repeat",
        Kind::Button,
        &[
            image("off", "transport_repeat_off"),
            image("on", "transport_repeat_on"),
        ],
    ),
    element("automode", Kind::Button, AUTOMATION),
    element(
        "status",
        Kind::StatusText,
        &[
            image("normal", "transport_status_bg"),
            image("error", "transport_status_bg_err"),
        ],
    ),
    element("sel", Kind::Text, &[image("normal", "transport_edit_bg")]),
    element(
        "bpm.edit",
        Kind::Text,
        &[image("normal", "transport_bpm_bg")],
    ),
    element("bpm.tap", Kind::Text, &[image("normal", "transport_bpm")]),
    element("curtimesig", Kind::PlainText, &[]),
    element(
        "timebase",
        Kind::Button,
        &[
            image("beat", "transport_timebase_beat"),
            image("time", "transport_timebase_time"),
        ],
    ),
    element("rate", Kind::Text, &[]),
    element("rate.fader", Kind::Fader, RATE_FADER),
];

const TRACK_FRAME: Element = element(
    "",
    Kind::TrackFrame,
    &[
        image("normal", "tcp_bg"),
        image("selected", "tcp_bgsel"),
        image("folder", "tcp_folderbg"),
        image("folder-selected", "tcp_folderbgsel"),
    ],
);

const MIXER_FRAME: Element = element(
    "",
    Kind::Frame,
    &[
        image("normal", "mcp_bg"),
        image("selected", "mcp_bgsel"),
        image("folder", "mcp_folderbg"),
        image("folder-selected", "mcp_folderbgsel"),
    ],
);

const MASTER_TRACK_FRAME: Element = element(
    "",
    Kind::Frame,
    &[
        image("normal", "tcp_mainbg"),
        image("selected", "tcp_mainbgsel"),
    ],
);

const MASTER_MIXER_FRAME: Element = element(
    "",
    Kind::Frame,
    &[
        image("normal", "mcp_mainbg"),
        image("selected", "mcp_mainbgsel"),
    ],
);

const ENVELOPE_FRAME: Element = element(
    "",
    Kind::Frame,
    &[
        image("normal", "envcp_bg"),
        image("selected", "envcp_bgsel"),
    ],
);

const TRANSPORT_FRAME: Element =
    element("", Kind::TransportFrame, &[image("normal", "transport_bg")]);

pub(crate) fn elements(panel: Panel) -> &'static [Element] {
    match panel {
        Panel::Track => TRACK,
        Panel::Mixer => MIXER,
        Panel::MasterTrack => MASTER_TRACK,
        Panel::MasterMixer => MASTER_MIXER,
        Panel::Envelope => ENVELOPE,
        Panel::Transport => TRANSPORT,
    }
}

pub(crate) fn frame(panel: Panel) -> &'static Element {
    match panel {
        Panel::Track => &TRACK_FRAME,
        Panel::Mixer => &MIXER_FRAME,
        Panel::MasterTrack => &MASTER_TRACK_FRAME,
        Panel::MasterMixer => &MASTER_MIXER_FRAME,
        Panel::Envelope => &ENVELOPE_FRAME,
        Panel::Transport => &TRANSPORT_FRAME,
    }
}
