//! Картинки вне панелей: тулбары, кнопки на клипах, проводник, таблицы и те, без
//! которых REAPER обходится.
//!
//! Мест и свойств у них нет — REAPER ставит их сам, тема решает только, как они
//! выглядят. Имена — из списка картинок REAPER и его стандартной темы.

use serde::{Deserialize, Serialize};

use crate::extras::extras;
use crate::format::Format;

/// Часть REAPER, которой принадлежит картинка.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Window {
    /// Фоны, вкладки и полосы прокрутки отдельных окон.
    Grounds,
    /// Главный тулбар и тулбар MIDI.
    Toolbar,
    /// Кнопки на клипах.
    Items,
    /// Дорожки трека и кнопки обозревателя файлов.
    Controls,
    /// Менеджер треков и другие таблицы.
    Tables,
    /// Окно маршрутов и плеер обозревателя файлов.
    Routing,
    /// Клавиши редактора MIDI.
    Keys,
    /// Метки на клипах и индикаторах.
    Marks,
    /// Кнопки, которые видны не всегда.
    Rare,
    /// Поле «Сведения о треке».
    Info,
}

impl Window {
    pub const ALL: [Self; 10] = [
        Self::Toolbar,
        Self::Items,
        Self::Controls,
        Self::Tables,
        Self::Routing,
        Self::Grounds,
        Self::Keys,
        Self::Marks,
        Self::Rare,
        Self::Info,
    ];

    /// Есть ли среди его картинок кнопки: им можно дать общий вид.
    pub fn has_buttons(self) -> bool {
        let mut own = window_images().filter(|image| image.window == self);
        own.any(|image| image.format == Format::Button)
    }
}

/// Картинка вне панелей.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowImage {
    pub window: Window,
    /// Имя файла без расширения.
    pub name: &'static str,
    pub format: Format,
    /// Размер одного кадра при 100 %.
    pub width: f32,
    pub height: f32,
    /// Без этой картинки REAPER обходится, поэтому в тему она попадает, только
    /// когда её поменяли.
    pub is_extra: bool,
    /// Картинка, которую REAPER берёт, пока этой нет.
    pub base: Option<&'static str>,
}

impl WindowImage {
    /// Кнопка из трёх кадров.
    const fn button(window: Window, name: &'static str, width: f32, height: f32) -> Self {
        Self {
            window,
            name,
            format: Format::Button,
            width,
            height,
            is_extra: false,
            base: None,
        }
    }

    /// Ставит ли её REAPER в своём размере, ничего не растягивая.
    pub fn is_fixed(&self) -> bool {
        matches!(self.window, Window::Marks | Window::Info)
    }

    /// Состояние картинки фона: у выделенной цвет другой.
    pub fn state(&self) -> &'static str {
        match self.name.ends_with("_sel") {
            true => "selected",
            false => "normal",
        }
    }
}

/// Отступ трека внутри папки: начало, середина и конец. Без этих картинок REAPER
/// рисует свои.
pub const FOLDER_INDENT: [&str; 3] = ["folder_start", "folder_indent", "folder_end"];
/// Клип в аранжировке: состояние и имя картинки.
pub const ITEM_IMAGES: [(&str, &str); 2] = [("normal", "item_bg"), ("selected", "item_bg_sel")];
/// Полосы прокрутки всех окон.
pub const SCROLLBAR: &str = "scrollbar";
/// Окончание имени крупной картинки для клипов.
pub const HIDPI: &str = "_hidpi";

type Names = &'static [&'static str];

const TOOLBAR: Names = &[
    "toolbar_blank",
    "toolbar_new",
    "toolbar_load",
    "toolbar_save",
    "toolbar_projprop",
    "toolbar_undo",
    "toolbar_redo",
    "toolbar_revert",
    "toolbar_metro_off",
    "toolbar_metro_on",
    "toolbar_xfade_off",
    "toolbar_xfade_on",
    "toolbar_group_off",
    "toolbar_group_on",
    "toolbar_ripple_off",
    "toolbar_ripple_one",
    "toolbar_ripple_all",
    "toolbar_envitem_off",
    "toolbar_envitem_on",
    "toolbar_grid_off",
    "toolbar_grid_on",
    "toolbar_snap_off",
    "toolbar_snap_on",
    "toolbar_relsnap_off",
    "toolbar_relsnap_on",
    "toolbar_lock_off",
    "toolbar_lock_on",
    "toolbar_dock_off",
    "toolbar_dock_on",
    "toolbar_filter_off",
    "toolbar_filter_on",
    "toolbar_quant_off",
    "toolbar_quant_on",
    "toolbar_replacemode",
    "toolbar_midi_itemsel_off",
    "toolbar_midi_itemsel_on",
    "toolbar_midi_tracksel_off",
    "toolbar_midi_tracksel_on",
    "toolbar_midi_mode_piano_roll",
    "toolbar_midi_mode_named_notes",
    "toolbar_midi_mode_event_list",
    "toolbar_midi_mode_musical_notation",
    "toolbar_midi_step",
];

const ITEMS: Names = &[
    "item_env_off",
    "item_env_on",
    "item_fx_off",
    "item_fx_on",
    "item_group",
    "item_group_sel",
    "item_lock_off",
    "item_lock_on",
    "item_mute_off",
    "item_mute_on",
    "item_note_off",
    "item_note_on",
    "item_pooled",
    "item_pooled_on",
    "item_props",
    "item_props_on",
    "item_rank",
    "item_rank_down",
    "item_rank_up",
    "item_timebase_beat",
    "item_timebase_beat_on",
    "item_timebase_time",
    "item_timebase_time_on",
];

const CONTROLS: Names = &[
    "gen_back",
    "gen_back_dark",
    "gen_back_on",
    "gen_back_on_dark",
    "gen_forward",
    "gen_forward_dark",
    "gen_forward_on",
    "gen_forward_on_dark",
    "gen_up",
    "gen_up_dark",
    "gen_refresh",
    "gen_refresh_dark",
    "gen_up_arrow",
    "gen_up_arrow_on",
    "gen_down_arrow",
    "gen_down_arrow_on",
    "fixed_lanes_big",
    "fixed_lanes_small",
    "fixed_lanes_one",
    "fixed_lanes_hidden",
];

/// Кнопки у дорожек трека не квадратные.
const LANES: [(&str, f32, f32); 4] = [
    ("lane_solo_off", 20.0, 24.0),
    ("lane_solo_on", 20.0, 24.0),
    ("lane_solo_up", 20.0, 16.0),
    ("lane_solo_down", 20.0, 16.0),
];

const TABLES: Names = &[
    "table_expand_off",
    "table_expand_on",
    "table_sub_expand_off",
    "table_sub_expand_on",
    "table_visible_off",
    "table_visible_on",
    "table_visible_partial",
    "table_mute_off",
    "table_mute_on",
    "table_solo_off",
    "table_solo_on",
    "table_recarm_off",
    "table_recarm_on",
    "table_locked_off",
    "table_locked_on",
    "table_locked_partial",
    "table_target_off",
    "table_target_on",
    "table_target_invalid",
    "table_remove_off",
    "table_remove_on",
];

pub fn window_images() -> impl Iterator<Item = WindowImage> {
    let square = |window, names: Names, side: f32| {
        let names = names.iter();
        names.map(move |name| WindowImage::button(window, name, side, side))
    };
    let lanes = LANES.iter();
    let lanes = lanes
        .map(|&(name, width, height)| WindowImage::button(Window::Controls, name, width, height));
    square(Window::Toolbar, TOOLBAR, 30.0)
        .chain(square(Window::Items, ITEMS, 14.0))
        .chain(square(Window::Controls, CONTROLS, 20.0))
        .chain(lanes)
        .chain(square(Window::Tables, TABLES, 16.0))
        .chain(extras())
}

/// Картинка с этим именем, если она живёт вне панелей.
pub fn window_image(name: &str) -> Option<WindowImage> {
    window_images().find(|image| image.name == name)
}
