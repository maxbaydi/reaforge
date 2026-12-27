//! Знак и цвет картинки, пока тема не задала свои.

use catalog::{Format, Panel, window_image, window_images};
use project::{Icon, Role};

/// Как выглядит кнопка в одном из состояний.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Preset {
    pub icon: Option<Icon>,
    /// Чем светится включённая кнопка. `None` — она выключена.
    pub lamp: Option<Role>,
}

const fn off(icon: Icon) -> Preset {
    Preset {
        icon: Some(icon),
        lamp: None,
    }
}

const fn on(icon: Icon, lamp: Role) -> Preset {
    Preset {
        icon: Some(icon),
        lamp: Some(lamp),
    }
}

/// Без знака: надпись на такой кнопке пишет сам REAPER.
const PLAIN: Preset = Preset {
    icon: None,
    lamp: None,
};

/// Светится ли кнопка в этом состоянии. `element` и `state` — из справочника.
pub fn is_lit(element: &str, state: &str) -> bool {
    preset(element, state).lamp.is_some()
}

/// `element` и `state` — из справочника.
pub(crate) fn preset(element: &str, state: &str) -> Preset {
    let state = state.strip_suffix("-vertical").unwrap_or(state);
    match (element, state) {
        ("mute", "on") => on(Icon::Mute, Role::Mute),
        ("mute", _) => off(Icon::Mute),
        ("solo", "on") => on(Icon::Solo, Role::Solo),
        ("solo", "defeat") => on(Icon::SoloSafe, Role::Solo),
        ("solo", _) => off(Icon::Solo),
        ("recarm" | "arm", "on") => on(Icon::Record, Role::Record),
        ("recarm", "auto") => off(Icon::RecordAuto),
        ("recarm", "auto-on") => on(Icon::RecordAuto, Role::Record),
        ("recarm", "no-record" | "auto-no-record") => on(Icon::NoRecord, Role::Record),
        ("recarm" | "arm", _) => off(Icon::Record),
        ("recmon", "on") => on(Icon::Speaker, Role::Monitor),
        ("recmon", "auto") => on(Icon::SpeakerAuto, Role::Monitor),
        ("recmon", _) => off(Icon::Speaker),
        ("recmode", "input") => off(Icon::Input),
        ("recmode", "output") => off(Icon::Output),
        ("recmode", _) => off(Icon::NoRecord),
        ("phase", "on") => on(Icon::Phase, Role::Accent),
        ("phase", _) => off(Icon::Phase),
        ("io", state) => routing(state),
        ("env" | "automode", state) => automation(state),
        ("fx", "on") => on(Icon::Effects, Role::Effects),
        ("fx", "off") => on(Icon::Effects, Role::Mute),
        ("fx", _) => off(Icon::Effects),
        ("fxin", "on") => on(Icon::InputEffects, Role::Effects),
        ("fxin", _) => off(Icon::InputEffects),
        ("fxbyp", "on") => on(Icon::Power, Role::Effects),
        ("fxbyp", "off") => on(Icon::Power, Role::Mute),
        ("fxbyp", _) => off(Icon::Power),
        ("folder", "on") => off(Icon::FolderOpen),
        ("folder", "last") => off(Icon::FolderEnd),
        ("folder", _) => off(Icon::FolderClosed),
        ("foldercomp", "small") => off(Icon::RowsSmall),
        ("foldercomp", "tiny") => off(Icon::RowsTiny),
        ("foldercomp", _) => off(Icon::RowsFull),
        ("mono", "on") => on(Icon::Mono, Role::Accent),
        ("mono", _) => off(Icon::Stereo),
        ("menubutton", _) => off(Icon::Menu),
        // `bypass` включён — огибающая обойдена, поэтому светится другое состояние.
        ("bypass", "off") => on(Icon::Power, Role::Automation),
        ("bypass", _) => off(Icon::Power),
        ("hide", _) => off(Icon::Close),
        ("learn", "on") => on(Icon::Learn, Role::Accent),
        ("learn", _) => off(Icon::Learn),
        ("mod", "on") => on(Icon::Wave, Role::Accent),
        ("mod", _) => off(Icon::Wave),
        (_, state) => transport(element, state),
    }
}

/// Кнопка REAPER в одном из состояний.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ButtonSign {
    pub image: &'static str,
    pub icon: Icon,
    pub is_on: bool,
}

/// Все кнопки со знаками: на панелях и вне их.
pub fn buttons() -> impl Iterator<Item = ButtonSign> {
    let panels = Panel::ALL.into_iter().flat_map(|panel| {
        let elements = catalog::elements(panel);
        elements.flat_map(|element| {
            let images = element.images.iter();
            let images = images
                .filter(|image| image.format(element.kind) == Some(Format::Button))
                .map(|image| {
                    (
                        image.name,
                        preset(element.id, image.state).icon,
                        image.state,
                    )
                });
            images
                .map(|(image, icon, state)| (image, icon, state == "on" || state.ends_with("-on")))
        })
    });
    let windows = window_images().filter(|known| known.format == Format::Button);
    let windows = windows.map(|known| {
        let name = without_tone(known.name);
        let is_on = name.ends_with("_on") || name.ends_with("_sel");
        (known.name, window_preset(known.name).icon, is_on)
    });
    let all = panels.chain(windows);
    all.filter_map(|(image, icon, is_on)| {
        let icon = icon?;
        Some(ButtonSign { image, icon, is_on })
    })
}

/// Имя картинки без отметки тёмного окна.
fn without_tone(name: &str) -> &str {
    name.strip_suffix("_dark").unwrap_or(name)
}

/// Имя кнопки вне панелей без её состояния.
pub(crate) fn window_stem(image: &str) -> &str {
    let name = without_tone(image);
    let states = [
        "_on",
        "_off",
        "_sel",
        "_partial",
        // Жёлоб с движком и два положения фазы.
        "bg_horz",
        "thumb_horz",
        "_norm",
        "_inv",
    ];
    let mut stems = states.iter().filter_map(|state| name.strip_suffix(state));
    stems.next().unwrap_or(name)
}

/// Встроенный знак кнопки вне панелей.
pub fn window_icon(image: &str) -> Option<Icon> {
    window_preset(image).icon
}

/// Знак кнопки панели, картинка которой так называется.
fn panel_preset(image: &str) -> Option<Preset> {
    let elements = Panel::ALL.into_iter().flat_map(catalog::elements);
    let mut found = elements.filter_map(|element| {
        let mut images = element.images.iter();
        let own = images.find(|own| own.name == image)?;
        Some(preset(element.id, own.state))
    });
    found.next()
}

/// Кнопки вне панелей — по имени картинки.
pub(crate) fn window_preset(name: &str) -> Preset {
    let base = window_image(name).and_then(|known| known.base);
    if let Some(preset) = base.and_then(panel_preset) {
        return preset;
    }
    let name = without_tone(name);
    match name {
        "midi_inline_noteview_rect" => off(Icon::PianoRoll),
        "midi_inline_noteview_triangle" => off(Icon::Play),
        "midi_inline_noteview_diamond" => off(Icon::Star),
        "midi_inline_fold_none" => off(Icon::RowsFull),
        "midi_inline_fold_unnamed" => off(Icon::RowsSmall),
        "midi_inline_fold_unused_unnamed" => off(Icon::RowsTiny),
        "midi_inline_fold_custom_view" => off(Icon::Visible),
        "midi_inline_scroll" => off(Icon::Menu),
        "midi_inline_close" => off(Icon::Close),
        "monitor_fx_byp" => on(Icon::Effects, Role::Mute),
        "monitor_fx_byp_byp" => on(Icon::Power, Role::Mute),
        name if name.starts_with("transport_basis_") => off(Icon::Beat),
        "toolbar_new" => off(Icon::New),
        "toolbar_load" => off(Icon::Open),
        "toolbar_save" => off(Icon::Save),
        "toolbar_projprop" => off(Icon::Settings),
        "toolbar_undo" => off(Icon::Undo),
        "toolbar_redo" => off(Icon::Redo),
        "toolbar_revert" => off(Icon::Revert),
        "toolbar_ripple_off" => off(Icon::Ripple),
        "toolbar_ripple_one" => on(Icon::RippleOne, Role::Accent),
        "toolbar_ripple_all" => on(Icon::RippleAll, Role::Record),
        "toolbar_replacemode" => off(Icon::Replace),
        "toolbar_midi_mode_piano_roll" => off(Icon::PianoRoll),
        "toolbar_midi_mode_named_notes" => off(Icon::NamedNotes),
        "toolbar_midi_mode_event_list" => off(Icon::EventList),
        "toolbar_midi_mode_musical_notation" => off(Icon::Notation),
        "toolbar_midi_step" => off(Icon::Step),
        "item_group" => off(Icon::Group),
        "item_group_sel" => on(Icon::Group, Role::Accent),
        "item_pooled" => off(Icon::Pool),
        "item_props" => off(Icon::Settings),
        "item_rank" => off(Icon::Take),
        "item_rank_up" => off(Icon::Up),
        "item_rank_down" => off(Icon::Down),
        "item_timebase_beat" => off(Icon::Beat),
        "item_timebase_time" => off(Icon::Clock),
        "fixed_lanes_big" => off(Icon::RowsSmall),
        "fixed_lanes_small" => off(Icon::RowsFull),
        "fixed_lanes_one" => off(Icon::RowsTiny),
        "fixed_lanes_hidden" => off(Icon::Hidden),
        "gen_back" => off(Icon::Left),
        "gen_forward" => off(Icon::Right),
        "gen_up" | "gen_up_arrow" | "lane_solo_up" => off(Icon::Up),
        "gen_down_arrow" | "lane_solo_down" => off(Icon::Down),
        "gen_refresh" => off(Icon::Refresh),
        "table_visible_partial" => on(Icon::Visible, Role::TextQuiet),
        "table_locked_partial" => on(Icon::Lock, Role::TextQuiet),
        "table_target_invalid" => on(Icon::NoRecord, Role::Record),
        _ => switch(name),
    }
}

/// Переключатели: `…_on` светится, `…_off` — нет.
fn switch(name: &str) -> Preset {
    let (stem, is_on) = match name.strip_suffix("_on") {
        Some(stem) => (stem, true),
        None => (name.strip_suffix("_off").unwrap_or(name), false),
    };
    let (icon, lamp) = match stem {
        "gen_midi" => (Icon::Notation, Role::Effects),
        "midi_inline_ccwithitems" => (Icon::MoveEnvelopes, Role::Automation),
        "monitor_fx" => (Icon::Effects, Role::Effects),
        "monitor_fx_byp" => (Icon::Power, Role::Effects),
        "toolbar_metro" => (Icon::Metronome, Role::Accent),
        "toolbar_xfade" => (Icon::Crossfade, Role::Accent),
        "toolbar_group" => (Icon::Group, Role::Accent),
        "toolbar_envitem" => (Icon::MoveEnvelopes, Role::Automation),
        "toolbar_grid" => (Icon::Grid, Role::Accent),
        "toolbar_snap" => (Icon::Snap, Role::Accent),
        "toolbar_relsnap" => (Icon::SnapRelative, Role::Accent),
        "toolbar_lock" | "item_lock" => {
            (if is_on { Icon::Lock } else { Icon::Unlock }, Role::Record)
        }
        "toolbar_dock" => (Icon::Dock, Role::Accent),
        "toolbar_filter" => (Icon::Filter, Role::Accent),
        "toolbar_quant" => (Icon::Quantize, Role::Accent),
        "toolbar_midi_itemsel" => (Icon::ItemSelect, Role::Accent),
        "toolbar_midi_tracksel" => (Icon::TrackSelect, Role::Accent),
        "item_env" => (Icon::Envelope, Role::Automation),
        "item_fx" => (Icon::Effects, Role::Effects),
        "item_mute" | "table_mute" => (Icon::Mute, Role::Mute),
        "item_note" => (Icon::Note, Role::Solo),
        "item_pooled" => (Icon::Pool, Role::Accent),
        "item_props" => (Icon::Settings, Role::Accent),
        "item_timebase_beat" => (Icon::Beat, Role::Accent),
        "item_timebase_time" => (Icon::Clock, Role::Accent),
        "gen_back" => (Icon::Left, Role::Accent),
        "gen_forward" => (Icon::Right, Role::Accent),
        "gen_up_arrow" => (Icon::Up, Role::Accent),
        "gen_down_arrow" => (Icon::Down, Role::Accent),
        "lane_solo" | "table_solo" => (Icon::Solo, Role::Solo),
        "table_recarm" => (Icon::Record, Role::Record),
        "table_visible" => (
            if is_on { Icon::Visible } else { Icon::Hidden },
            Role::Accent,
        ),
        "table_locked" => (if is_on { Icon::Lock } else { Icon::Unlock }, Role::Record),
        "table_expand" | "table_sub_expand" => {
            return off(if is_on { Icon::Down } else { Icon::Right });
        }
        "table_target" => (Icon::Target, Role::Accent),
        "table_remove" => (Icon::Remove, Role::Record),
        _ => return PLAIN,
    };
    match is_on {
        true => on(icon, lamp),
        false => off(icon),
    }
}

/// Маршруты трека. `-off` — отправка в мастер выключена.
fn routing(state: &str) -> Preset {
    let (route, lamp) = match state.strip_suffix("-off") {
        Some(route) => (route, Some(Role::Mute)),
        None => (state, None),
    };
    let icon = match route {
        "send" => Icon::Send,
        "receive" => Icon::Receive,
        "both" => Icon::SendReceive,
        _ => Icon::Route,
    };
    Preset {
        icon: Some(icon),
        lamp,
    }
}

fn automation(state: &str) -> Preset {
    match state {
        "read" => on(Icon::Read, Role::Automation),
        "touch" => on(Icon::Touch, Role::Solo),
        "latch" => on(Icon::Latch, Role::Monitor),
        "write" => on(Icon::Write, Role::Record),
        "preview" => on(Icon::Preview, Role::Accent),
        "bypass" => on(Icon::Power, Role::Mute),
        _ => off(Icon::Envelope),
    }
}

fn transport(element: &str, state: &str) -> Preset {
    match (element, state) {
        ("rew", _) => off(Icon::Home),
        ("fwd", _) => off(Icon::End),
        ("stop", _) => off(Icon::Stop),
        ("play", "on") => on(Icon::Play, Role::Automation),
        ("play", "sync") => off(Icon::PlaySync),
        ("play", "sync-on") => on(Icon::PlaySync, Role::Automation),
        ("play", _) => off(Icon::Play),
        ("pause", "on") => on(Icon::Pause, Role::Accent),
        ("pause", _) => off(Icon::Pause),
        ("rec", "on") => on(Icon::Record, Role::Record),
        ("rec", "item") => off(Icon::RecordItem),
        ("rec", "item-on") => on(Icon::RecordItem, Role::Record),
        ("rec", "loop") => off(Icon::RecordLoop),
        ("rec", "loop-on") => on(Icon::RecordLoop, Role::Record),
        ("rec", _) => off(Icon::Record),
        ("repeat", "on") => on(Icon::Repeat, Role::Accent),
        ("repeat", _) => off(Icon::Repeat),
        ("timebase", "time") => off(Icon::Clock),
        ("timebase", _) => off(Icon::Beat),
        _ => PLAIN,
    }
}

#[cfg(test)]
mod tests {
    use catalog::{Format, Kind};

    use super::*;

    #[test]
    fn every_button_of_reaper_has_a_sign() {
        for panel in Panel::ALL {
            let elements = catalog::elements(panel);
            for element in elements.filter(|element| element.kind == Kind::Button) {
                for image in element.images {
                    let preset = preset(element.id, image.state);
                    assert!(preset.icon.is_some(), "{} {}", element.id, image.state);
                }
            }
        }
        let buttons = window_images().filter(|known| known.format == Format::Button);
        for known in buttons.filter(|known| known.name != "toolbar_blank") {
            let preset = window_preset(known.name);
            assert!(preset.icon.is_some(), "{}", known.name);
        }
    }
}
