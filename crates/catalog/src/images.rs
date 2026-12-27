//! Картинки элементов по состояниям.

use crate::Image;

pub(crate) const fn image(state: &'static str, name: &'static str) -> Image {
    Image { state, name }
}

pub(crate) const TRACK_ENV: &[Image] = &[
    image("trim", "track_env"),
    image("read", "track_env_read"),
    image("touch", "track_env_touch"),
    image("write", "track_env_write"),
    image("latch", "track_env_latch"),
    image("preview", "track_env_preview"),
];

pub(crate) const MIXER_ENV: &[Image] = &[
    image("trim", "mcp_env"),
    image("read", "mcp_env_read"),
    image("touch", "mcp_env_touch"),
    image("write", "mcp_env_write"),
    image("latch", "mcp_env_latch"),
    image("preview", "mcp_env_preview"),
];

pub(crate) const AUTOMATION: &[Image] = &[
    image("off", "global_off"),
    image("bypass", "global_bypass"),
    image("trim", "global_trim"),
    image("read", "global_read"),
    image("touch", "global_touch"),
    image("write", "global_write"),
    image("latch", "global_latch"),
    image("preview", "global_preview"),
];

pub(crate) const TRACK_MUTE: &[Image] =
    &[image("off", "track_mute_off"), image("on", "track_mute_on")];

pub(crate) const TRACK_SOLO: &[Image] = &[
    image("off", "track_solo_off"),
    image("on", "track_solo_on"),
    image("defeat", "tcp_solodefeat_on"),
];

pub(crate) const TRACK_PHASE: &[Image] = &[
    image("off", "track_phase_norm"),
    image("on", "track_phase_inv"),
];

pub(crate) const TRACK_ARM: &[Image] = &[
    image("off", "track_recarm_off"),
    image("on", "track_recarm_on"),
    image("auto", "track_recarm_auto"),
    image("auto-on", "track_recarm_auto_on"),
    image("no-record", "track_recarm_norec"),
    image("auto-no-record", "track_recarm_auto_norec"),
];

pub(crate) const TRACK_RECORD_MODE: &[Image] = &[
    image("input", "track_recmode_in"),
    image("output", "track_recmode_out"),
    image("off", "track_recmode_off"),
];

pub(crate) const TRACK_MONITOR: &[Image] = &[
    image("off", "track_monitor_off"),
    image("on", "track_monitor_on"),
    image("auto", "track_monitor_auto"),
];

pub(crate) const TRACK_FX: &[Image] = &[
    image("empty", "track_fx_empty"),
    image("on", "track_fx_norm"),
    image("off", "track_fx_dis"),
];

pub(crate) const TRACK_INPUT_FX: &[Image] = &[
    image("empty", "track_fx_in_empty"),
    image("on", "track_fx_in_norm"),
];

pub(crate) const TRACK_IO: &[Image] = &[
    image("none", "track_io"),
    image("send", "track_io_s"),
    image("receive", "track_io_r"),
    image("both", "track_io_s_r"),
    image("none-off", "track_io_dis"),
    image("send-off", "track_io_s_dis"),
    image("receive-off", "track_io_r_dis"),
    image("both-off", "track_io_s_r_dis"),
];

pub(crate) const TRACK_MONO: &[Image] = &[image("off", "track_stereo"), image("on", "track_mono")];

pub(crate) const MIXER_MUTE: &[Image] = &[image("off", "mcp_mute_off"), image("on", "mcp_mute_on")];

pub(crate) const MIXER_SOLO: &[Image] = &[
    image("off", "mcp_solo_off"),
    image("on", "mcp_solo_on"),
    image("defeat", "mcp_solodefeat_on"),
];

pub(crate) const MIXER_PHASE: &[Image] =
    &[image("off", "mcp_phase_norm"), image("on", "mcp_phase_inv")];

pub(crate) const MIXER_ARM: &[Image] = &[
    image("off", "mcp_recarm_off"),
    image("on", "mcp_recarm_on"),
    image("auto", "mcp_recarm_auto"),
    image("auto-on", "mcp_recarm_auto_on"),
    image("no-record", "mcp_recarm_norec"),
    image("auto-no-record", "mcp_recarm_auto_norec"),
];

pub(crate) const MIXER_RECORD_MODE: &[Image] = &[
    image("input", "mcp_recmode_in"),
    image("output", "mcp_recmode_out"),
    image("off", "mcp_recmode_off"),
];

pub(crate) const MIXER_MONITOR: &[Image] = &[
    image("off", "mcp_monitor_off"),
    image("on", "mcp_monitor_on"),
    image("auto", "mcp_monitor_auto"),
];

pub(crate) const MIXER_FX: &[Image] = &[
    image("empty", "mcp_fx_empty"),
    image("on", "mcp_fx_norm"),
    image("off", "mcp_fx_dis"),
];

pub(crate) const MIXER_INPUT_FX: &[Image] = &[
    image("empty", "mcp_fx_in_empty"),
    image("on", "mcp_fx_in_norm"),
];

pub(crate) const MIXER_IO: &[Image] = &[
    image("none", "mcp_io"),
    image("send", "mcp_io_s"),
    image("receive", "mcp_io_r"),
    image("both", "mcp_io_s_r"),
    image("none-off", "mcp_io_dis"),
    image("send-off", "mcp_io_s_dis"),
    image("receive-off", "mcp_io_r_dis"),
    image("both-off", "mcp_io_s_r_dis"),
];

pub(crate) const MIXER_MONO: &[Image] = &[image("off", "mcp_stereo"), image("on", "mcp_mono")];

pub(crate) const FX_BYPASS: &[Image] = &[
    image("empty", "track_fxempty_h"),
    image("on", "track_fxon_h"),
    image("off", "track_fxoff_h"),
    image("empty-vertical", "track_fxempty_v"),
    image("on-vertical", "track_fxon_v"),
    image("off-vertical", "track_fxoff_v"),
];

pub(crate) const TRACK_FOLDER: &[Image] = &[
    image("off", "track_folder_off"),
    image("on", "track_folder_on"),
    image("last", "track_folder_last"),
];

pub(crate) const FOLDER_SIZE: &[Image] = &[
    image("off", "track_fcomp_off"),
    image("small", "track_fcomp_small"),
    image("tiny", "track_fcomp_tiny"),
];

pub(crate) const MIXER_FOLDER: &[Image] = &[
    image("on", "mcp_folder_on"),
    image("last", "mcp_folder_last"),
];

pub(crate) const TRACK_VOLUME: &[Image] = &[
    image("track", "tcp_volbg"),
    image("thumb", "tcp_volthumb"),
    image("track-vertical", "tcp_volbg_vert"),
    image("thumb-vertical", "tcp_volthumb_vert"),
    image("knob", "tcp_vol_knob_stack"),
];

pub(crate) const TRACK_PAN: &[Image] = &[
    image("track", "tcp_panbg"),
    image("thumb", "tcp_panthumb"),
    image("track-vertical", "tcp_panbg_vert"),
    image("thumb-vertical", "tcp_panthumb_vert"),
    image("knob", "tcp_pan_knob_stack"),
];

pub(crate) const TRACK_WIDTH: &[Image] = &[
    image("track", "tcp_widthbg"),
    image("thumb", "tcp_widththumb"),
    image("track-vertical", "tcp_widthbg_vert"),
    image("thumb-vertical", "tcp_widththumb_vert"),
    image("knob", "tcp_wid_knob_stack"),
];

pub(crate) const MIXER_VOLUME: &[Image] = &[
    image("track", "mcp_volbg_horz"),
    image("thumb", "mcp_volthumb_horz"),
    image("track-vertical", "mcp_volbg"),
    image("thumb-vertical", "mcp_volthumb"),
    image("knob", "mcp_vol_knob_stack"),
];

pub(crate) const MASTER_MIXER_VOLUME: &[Image] = &[
    image("track", "mcp_master_volbg_horz"),
    image("thumb", "mcp_master_volthumb_horz"),
    image("track-vertical", "mcp_master_volbg"),
    image("thumb-vertical", "mcp_master_volthumb"),
    image("knob", "mcp_vol_knob_stack"),
];

pub(crate) const MIXER_PAN: &[Image] = &[
    image("track", "mcp_panbg"),
    image("thumb", "mcp_panthumb"),
    image("track-vertical", "mcp_panbg_vert"),
    image("thumb-vertical", "mcp_panthumb_vert"),
    image("knob", "mcp_pan_knob_stack"),
];

pub(crate) const MIXER_WIDTH: &[Image] = &[
    image("track", "mcp_widthbg"),
    image("thumb", "mcp_widththumb"),
    image("track-vertical", "mcp_widthbg_vert"),
    image("thumb-vertical", "mcp_widththumb_vert"),
    image("knob", "mcp_wid_knob_stack"),
];

pub(crate) const ENVELOPE_FADER: &[Image] = &[
    image("track", "envcp_faderbg"),
    image("thumb", "envcp_fader"),
    image("track-vertical", "envcp_faderbg_vert"),
    image("thumb-vertical", "envcp_fader_vert"),
    image("knob", "envcp_knob_stack"),
];

pub(crate) const RATE_FADER: &[Image] = &[
    image("track", "transport_playspeedbg"),
    image("thumb", "transport_playspeedthumb"),
    image("track-vertical", "transport_playspeedbg_vert"),
    image("thumb-vertical", "transport_playspeedthumb_vert"),
];

pub(crate) const TRACK_METER: &[Image] = &[
    image("background", "meter_bg_tcp"),
    image("overlay", "meter_ol_tcp"),
    image("strip", "meter_strip_h"),
    image("strip-vertical", "meter_strip_v"),
    image("clip", "meter_clip_h"),
    image("clip-vertical", "meter_clip_v"),
];

pub(crate) const MIXER_METER: &[Image] = &[
    image("background", "meter_bg_mcp"),
    image("overlay", "meter_ol_mcp"),
    image("strip", "meter_strip_h"),
    image("strip-vertical", "meter_strip_v"),
    image("clip", "meter_clip_h"),
    image("clip-vertical", "meter_clip_v"),
];

/// Рисунок поверх индикатора мастера в микшере. Он закрывает и строку RMS.
pub const MASTER_OVERLAY: &str = "meter_ol_mcp_master";

pub(crate) const MASTER_MIXER_METER: &[Image] = &[
    image("background", "meter_bg_mcp_master"),
    image("overlay", MASTER_OVERLAY),
    image("strip", "meter_strip_h"),
    image("strip-vertical", "meter_strip_v"),
    image("clip", "meter_clip_h"),
    image("clip-vertical", "meter_clip_v"),
];

pub(crate) const TRACK_FX_LIST: &[Image] = &[
    image("background", "tcp_fxlist_bg"),
    image("on", "tcp_fxlist_norm"),
    image("bypass", "tcp_fxlist_byp"),
    image("offline", "tcp_fxlist_off"),
    image("empty", "tcp_fxlist_empty"),
];

pub(crate) const TRACK_SEND_LIST: &[Image] = &[
    image("background", "tcp_sendlist_bg"),
    image("on", "tcp_sendlist_norm"),
    image("mute", "tcp_sendlist_mute"),
    image("empty", "tcp_sendlist_empty"),
    image("meter", "tcp_sendlist_meter"),
    image("knob", "tcp_sendlist_knob"),
];

pub(crate) const MASTER_TRACK_FX_LIST: &[Image] = &[
    image("background", "tcp_master_fxlist_bg"),
    image("on", "tcp_master_fxlist_norm"),
    image("bypass", "tcp_master_fxlist_byp"),
    image("offline", "tcp_master_fxlist_off"),
    image("empty", "tcp_master_fxlist_empty"),
];

pub(crate) const MASTER_TRACK_SEND_LIST: &[Image] = &[
    image("background", "tcp_master_sendlist_bg"),
    image("on", "tcp_master_sendlist_norm"),
    image("mute", "tcp_master_sendlist_mute"),
    image("empty", "tcp_master_sendlist_empty"),
    image("meter", "tcp_master_sendlist_meter"),
    image("knob", "tcp_master_sendlist_knob"),
];

pub(crate) const MIXER_FX_LIST: &[Image] = &[
    image("background", "mcp_fxlist_bg"),
    image("on", "mcp_fxlist_norm"),
    image("bypass", "mcp_fxlist_byp"),
    image("offline", "mcp_fxlist_off"),
    image("empty", "mcp_fxlist_empty"),
];

pub(crate) const MIXER_SEND_LIST: &[Image] = &[
    image("background", "mcp_sendlist_bg"),
    image("on", "mcp_sendlist_norm"),
    image("mute", "mcp_sendlist_mute"),
    image("empty", "mcp_sendlist_empty"),
    image("meter", "mcp_sendlist_meter"),
    image("knob", "mcp_sendlist_knob"),
];

pub(crate) const MASTER_MIXER_FX_LIST: &[Image] = &[
    image("background", "mcp_master_fxlist_bg"),
    image("on", "mcp_master_fxlist_norm"),
    image("bypass", "mcp_master_fxlist_byp"),
    image("offline", "mcp_master_fxlist_off"),
    image("empty", "mcp_master_fxlist_empty"),
];

pub(crate) const MASTER_MIXER_SEND_LIST: &[Image] = &[
    image("background", "mcp_master_sendlist_bg"),
    image("on", "mcp_master_sendlist_norm"),
    image("mute", "mcp_master_sendlist_mute"),
    image("empty", "mcp_master_sendlist_empty"),
    image("meter", "mcp_master_sendlist_meter"),
    image("knob", "mcp_master_sendlist_knob"),
];

pub(crate) const TRACK_PARAMETERS: &[Image] = &[
    image("background", "tcp_fxparm_bg"),
    image("on", "tcp_fxparm_norm"),
    image("bypass", "tcp_fxparm_byp"),
    image("offline", "tcp_fxparm_off"),
    image("empty", "tcp_fxparm_empty"),
    image("knob", "tcp_fxparm_knob_stack"),
];

pub(crate) const MIXER_PARAMETERS: &[Image] = &[
    image("background", "mcp_fxparm_bg"),
    image("on", "mcp_fxparm_norm"),
    image("bypass", "mcp_fxparm_byp"),
    image("offline", "mcp_fxparm_off"),
    image("empty", "mcp_fxparm_empty"),
    image("knob", "mcp_fxparm_knob_stack"),
];
