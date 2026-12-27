//! Картинки, без которых REAPER обходится: рисует сам или берёт картинку панели.
//!
//! Что он берёт вместо каждой, проверено опытами в REAPER 7.84.

use crate::format::{Axis, Format};
use crate::windows::{SCROLLBAR, Window, WindowImage};

/// Имя картинки и та, которую REAPER берёт вместо неё.
type Pairs = &'static [(&'static str, Option<&'static str>)];
/// Картинка своего размера: имя, ширина и высота при 100 %.
type Images = &'static [(&'static str, f32, f32)];

/// Фоны: REAPER растягивает их, поэтому нарисованы они крупно.
const GROUNDS: Images = &[
    ("toolbar_bg", 480.0, 80.0),
    ("tab_down", 80.0, 24.0),
    ("tab_down_sel", 80.0, 24.0),
    ("tab_up", 80.0, 24.0),
    ("tab_up_sel", 80.0, 24.0),
    ("transport_group_bg", 120.0, 36.0),
];

/// Полосы прокрутки аранжировки и редактора MIDI.
const SCROLLBARS: [&str; 2] = ["scrollbar_2", "scrollbar_3"];

const KEYS: Images = &[
    ("piano_white_key", 130.0, 20.0),
    ("piano_white_key_sel", 130.0, 20.0),
    ("piano_black_key", 80.0, 12.0),
    ("piano_black_key_sel", 80.0, 12.0),
];

/// Картинки, которые REAPER берёт только все вместе: без одной он рисует место сам.
const SETS: [&[&str]; 3] = [
    &[
        "piano_white_key",
        "piano_white_key_sel",
        "piano_black_key",
        "piano_black_key_sel",
    ],
    &["tab_down", "tab_down_sel"],
    &["tab_up", "tab_up_sel"],
];

/// Все, без кого эта картинка не действует, вместе с нею самой.
pub fn partners(image: &str) -> &'static [&'static str] {
    let mut sets = SETS.into_iter();
    sets.find(|set| set.contains(&image)).unwrap_or_default()
}

/// Чем REAPER красит место, пока картинки нет. Всё это — ключи цветов окон.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Place {
    pub face: Option<&'static str>,
    /// Что лежит под картинкой: сама она прозрачной для REAPER не бывает.
    pub under: Option<&'static str>,
    /// Черта по нижнему краю.
    pub line: Option<&'static str>,
}

/// Место, которое закрывает эта картинка.
pub fn place(image: &str) -> Place {
    let (face, under, line) = match image {
        "toolbar_bg" => (Some("col_main_bg2"), Some("col_main_bg2"), None),
        "tab_down" | "tab_up" => (Some("docker_unselface"), Some("docker_bg"), None),
        "tab_down_sel" | "tab_up_sel" => (Some("docker_selface"), Some("docker_bg"), None),
        "piano_white_key" => (Some("midi_pkey1"), Some("midi_pkey1"), Some("midi_pkey3")),
        "piano_white_key_sel" => (None, Some("midi_pkey1"), Some("midi_pkey3")),
        "piano_black_key" => (Some("midi_pkey2"), None, None),
        _ => (None, None, None),
    };
    Place { face, under, line }
}

/// Метки стоят в своём размере.
const MARKS: Images = &[
    ("item_seldot", 9.0, 9.0),
    ("meter_mute", 12.0, 12.0),
    ("meter_unsolo", 12.0, 12.0),
    ("meter_solodim", 12.0, 12.0),
    ("meter_automute", 12.0, 12.0),
    ("meter_foldermute", 12.0, 12.0),
    ("gen_knob_bg_small", 20.0, 20.0),
];

/// Кнопки окна маршрутов.
const ROUTING: Pairs = &[
    ("gen_mute_off", Some("track_mute_off")),
    ("gen_mute_on", Some("track_mute_on")),
    ("gen_solo_off", Some("track_solo_off")),
    ("gen_solo_on", Some("track_solo_on")),
    ("gen_phase_norm", Some("track_phase_norm")),
    ("gen_phase_inv", Some("track_phase_inv")),
    ("gen_stereo", Some("track_stereo")),
    ("gen_mono", Some("track_mono")),
    ("gen_env", Some("track_env")),
    ("gen_env_read", Some("track_env_read")),
    ("gen_env_touch", Some("track_env_touch")),
    ("gen_env_latch", Some("track_env_latch")),
    ("gen_env_write", Some("track_env_write")),
    ("gen_env_preview", Some("track_env_preview")),
    ("gen_io", Some("track_io")),
    ("gen_midi_off", None),
    ("gen_midi_on", None),
];

/// Кнопки прослушивания в обозревателе файлов.
const PLAYBACK: Pairs = &[
    ("gen_home", Some("transport_home")),
    ("gen_end", Some("transport_end")),
    ("gen_play", Some("transport_play")),
    ("gen_play_on", Some("transport_play_on")),
    ("gen_pause", Some("transport_pause")),
    ("gen_pause_on", Some("transport_pause_on")),
    ("gen_stop", Some("transport_stop")),
    ("gen_repeat_off", Some("transport_repeat_off")),
    ("gen_repeat_on", Some("transport_repeat_on")),
];

/// Фейдеры тех же окон: имя, основа и вся длина хода.
const FADERS: [(&str, Format, &str, f32); 4] = [
    (
        "gen_volbg_horz",
        Format::Groove(Axis::Horizontal),
        "tcp_volbg",
        150.0,
    ),
    (
        "gen_volthumb_horz",
        Format::Thumb(Axis::Horizontal),
        "tcp_volthumb",
        150.0,
    ),
    (
        "gen_panbg_horz",
        Format::Groove(Axis::Horizontal),
        "tcp_panbg",
        75.0,
    ),
    (
        "gen_panthumb_horz",
        Format::Thumb(Axis::Horizontal),
        "tcp_panthumb",
        75.0,
    ),
];
/// Высота кнопок и фейдеров окна маршрутов и кнопок прослушивания.
const ROUTING_SIDE: f32 = 20.0;
const PLAYBACK_SIDE: f32 = 24.0;

/// Кнопки, которые видны не всегда: в редакторе MIDI внутри клипа, у темпа и у
/// эффектов прослушивания.
const RARE: Images = &[
    ("midi_inline_noteview_rect", 14.0, 14.0),
    ("midi_inline_noteview_triangle", 14.0, 14.0),
    ("midi_inline_noteview_diamond", 14.0, 14.0),
    ("midi_inline_fold_none", 14.0, 14.0),
    ("midi_inline_fold_unnamed", 14.0, 14.0),
    ("midi_inline_fold_unused_unnamed", 14.0, 14.0),
    ("midi_inline_fold_custom_view", 14.0, 14.0),
    ("midi_inline_ccwithitems_off", 14.0, 14.0),
    ("midi_inline_ccwithitems_on", 14.0, 14.0),
    ("midi_inline_scroll", 14.0, 14.0),
    ("midi_inline_close", 14.0, 14.0),
    ("transport_basis_quarter", 40.0, 24.0),
    ("transport_basis_quarter_dotted", 40.0, 24.0),
    ("transport_basis_eighth", 40.0, 24.0),
    ("transport_basis_eighth_dotted", 40.0, 24.0),
    ("transport_basis_half", 40.0, 24.0),
    ("transport_basis_half_dotted", 40.0, 24.0),
    ("monitor_fx_off", 60.0, 16.0),
    ("monitor_fx_on", 60.0, 16.0),
    ("monitor_fx_byp", 60.0, 16.0),
    ("monitor_fx_byp_off", 16.0, 16.0),
    ("monitor_fx_byp_on", 16.0, 16.0),
    ("monitor_fx_byp_byp", 16.0, 16.0),
];

/// Надписи и значки поля «Сведения о треке»: REAPER кладёт их друг на друга.
const INFO: &[&str] = &[
    "tcp_infoblock_mute",
    "tcp_infoblock_automute",
    "tcp_infoblock_foldermute",
    "tcp_infoblock_notsolo",
    "tcp_infoblock_solo_soloinplace",
    "tcp_infoblock_solo_solodefeat",
    "tcp_infoblock_recarm_input",
    "tcp_infoblock_recarm_midi_overdub",
    "tcp_infoblock_recarm_midi_replace",
    "tcp_infoblock_recarm_output_postfade",
    "tcp_infoblock_recarm_output_prefade",
    "tcp_infoblock_recarm_norec",
    "tcp_infoblock_env",
    "tcp_infoblock_env_read",
    "tcp_infoblock_env_touch",
    "tcp_infoblock_env_touched",
    "tcp_infoblock_env_latch",
    "tcp_infoblock_env_latched",
    "tcp_infoblock_env_write",
    "tcp_infoblock_env_preview",
    "tcp_infoblock_env_preview_latched",
    "tcp_infoblock_io",
    "tcp_infoblock_io_s",
    "tcp_infoblock_io_r",
    "tcp_infoblock_io_s_r",
    "tcp_infoblock_io_dis",
    "tcp_infoblock_io_s_dis",
    "tcp_infoblock_io_r_dis",
    "tcp_infoblock_io_s_r_dis",
    "tcp_infoblock_io_refer_s",
    "tcp_infoblock_io_refer_r",
    "tcp_infoblock_io_refer_s_r",
    "tcp_infoblock_phase_normal",
    "tcp_infoblock_phase_invert",
    "tcp_infoblock_vol_bg",
    "tcp_infoblock_pan_bg",
    "tcp_infoblock_panl_bg",
    "tcp_infoblock_panr_bg",
    "tcp_infoblock_width_bg",
    "tcp_infoblock_timebase_beat",
    "tcp_infoblock_timebase_beat_on",
    "tcp_infoblock_timebase_time",
    "tcp_infoblock_timebase_time_on",
    "tcp_infoblock_pinned_override",
    "tcp_infoblock_hidden_override",
];
const INFO_SIZE: (f32, f32) = (60.0, 20.0);

fn extra(
    window: Window,
    format: Format,
    name: &'static str,
    base: Option<&'static str>,
    (width, height): (f32, f32),
) -> WindowImage {
    WindowImage {
        window,
        name,
        format,
        width,
        height,
        is_extra: true,
        base,
    }
}

fn sized(window: Window, format: Format, images: Images) -> impl Iterator<Item = WindowImage> {
    let images = images.iter();
    images.map(move |&(name, width, height)| extra(window, format, name, None, (width, height)))
}

pub(crate) fn extras() -> impl Iterator<Item = WindowImage> {
    let bars = SCROLLBARS.into_iter().map(|name| {
        let base = Some(SCROLLBAR);
        extra(Window::Grounds, Format::Scrollbar, name, base, (1.0, 1.0))
    });
    let buttons = [(ROUTING, ROUTING_SIDE), (PLAYBACK, PLAYBACK_SIDE)];
    let buttons = buttons.into_iter().flat_map(|(pairs, side)| {
        let button = move |&(name, base): &(&'static str, Option<&'static str>)| {
            extra(Window::Routing, Format::Button, name, base, (side, side))
        };
        pairs.iter().map(button)
    });
    let faders = FADERS.into_iter().map(|(name, format, base, length)| {
        let size = (length, ROUTING_SIDE);
        extra(Window::Routing, format, name, Some(base), size)
    });
    let info = INFO.iter();
    let info = info.map(|name| extra(Window::Info, Format::Backdrop, name, None, INFO_SIZE));
    sized(Window::Grounds, Format::Backdrop, GROUNDS)
        .chain(bars)
        .chain(sized(Window::Keys, Format::Backdrop, KEYS))
        .chain(sized(Window::Marks, Format::Backdrop, MARKS))
        .chain(buttons)
        .chain(faders)
        .chain(sized(Window::Rare, Format::Button, RARE))
        .chain(info)
}
