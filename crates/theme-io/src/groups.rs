//! Ключи цветов по областям REAPER.
//!
//! В теме около 420 ключей вида `col_tr1_bg`. Здесь они разложены по тому, что
//! закрашивают, а ключи, которые цветами не являются, отделены: запись цвета
//! поверх режима наложения ломает отрисовку. Таблицы — из `fts-themer`.

/// Область REAPER, которую закрашивает ключ.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Group {
    Main,
    Arrange,
    Items,
    Tcp,
    Mcp,
    Meters,
    Envelopes,
    Midi,
    Transport,
    Other,
    /// Режимы наложения и флаги — не цвета.
    Modes,
}

impl Group {
    /// Порядок показа: частое первым, прочее последним.
    pub const ALL: [Self; 11] = [
        Self::Main,
        Self::Arrange,
        Self::Items,
        Self::Tcp,
        Self::Mcp,
        Self::Meters,
        Self::Envelopes,
        Self::Midi,
        Self::Transport,
        Self::Other,
        Self::Modes,
    ];

    pub fn of(key: &str) -> Self {
        let key = key.to_ascii_lowercase();
        if !is_color(&key) {
            return Self::Modes;
        }
        let exact = EXACT.iter().find(|(name, _)| *name == key);
        let by_prefix = || PREFIXES.iter().find(|(prefix, _)| key.starts_with(prefix));
        exact
            .or_else(by_prefix)
            .map_or(Self::Other, |(_, group)| *group)
    }
}

/// Ключи, которые по приставке попали бы не туда.
const EXACT: &[(&str, Group)] = &[
    ("col_mixerbg", Group::Mcp),
    ("col_arrangebg", Group::Arrange),
    ("col_tl_bg", Group::Arrange),
    ("col_tl_bgsel", Group::Arrange),
    ("col_tl_fg", Group::Arrange),
    ("col_tl_fg2", Group::Arrange),
    ("col_cursor", Group::Arrange),
    ("col_cursor2", Group::Arrange),
    ("col_gridlines", Group::Arrange),
    ("col_gridlines2", Group::Arrange),
    ("col_gridlines3", Group::Arrange),
    ("col_seltrack", Group::Tcp),
    ("col_seltrack2", Group::Mcp),
    ("col_toolbar_frame", Group::Main),
    ("col_offlinetext", Group::Items),
    ("col_fadearm", Group::Items),
    ("col_fadearm2", Group::Items),
    ("col_fadearm3", Group::Items),
    ("playrate_edited", Group::Transport),
    ("timesig_sel", Group::Arrange),
    ("region", Group::Arrange),
    ("region_lane_bg", Group::Arrange),
    ("region_lane_text", Group::Arrange),
    ("marker", Group::Arrange),
    ("marker_lane_bg", Group::Arrange),
    ("marker_lane_text", Group::Arrange),
    ("areasel_fill", Group::Arrange),
    ("areasel_outline", Group::Arrange),
    ("autogroup", Group::Items),
    ("activetake_tag", Group::Items),
    ("selitem_tag", Group::Items),
    ("guideline_color", Group::Arrange),
    ("arrange_vgrid", Group::Arrange),
    ("group_0", Group::Items),
];

/// Действует первая подошедшая приставка: `col_vu` стоит раньше `col_`.
const PREFIXES: &[(&str, Group)] = &[
    ("midi_", Group::Midi),
    ("midioct", Group::Midi),
    ("col_mi_", Group::Items),
    ("col_vu", Group::Meters),
    ("col_peaks", Group::Items),
    ("col_env", Group::Envelopes),
    ("env_", Group::Envelopes),
    ("col_tcp", Group::Tcp),
    ("col_tr", Group::Tcp),
    ("col_mcp", Group::Mcp),
    ("mcp_", Group::Mcp),
    ("tcp_", Group::Tcp),
    ("col_trans", Group::Transport),
    ("trans_", Group::Transport),
    ("col_toolbar", Group::Main),
    ("col_main", Group::Main),
    ("col_buttonbg", Group::Main),
    ("col_tl_", Group::Arrange),
    ("col_explorer", Group::Main),
    ("col_routing", Group::Tcp),
    ("item_", Group::Items),
    ("take_", Group::Items),
    ("marker", Group::Arrange),
    ("region", Group::Arrange),
    ("meter", Group::Meters),
    ("vu", Group::Meters),
    ("envcp", Group::Envelopes),
    ("group_", Group::Items),
    ("col_", Group::Other),
];

const NON_COLOR_SUFFIXES: &[&str] = &["_drawmode", "drawmode", "_mode", "_flags", "_blend"];

const NON_COLOR_KEYS: &[&str] = &[
    "activetake_tag",
    "autogroup",
    "selitem_tag",
    "peaksedges",
    "col_nodarkmodemiscwnd",
];

/// Цвет ли это. Для остальных ключей палитру показывать нельзя.
pub fn is_color(key: &str) -> bool {
    let key = key.to_ascii_lowercase();
    !NON_COLOR_KEYS.contains(&key.as_str())
        && !NON_COLOR_SUFFIXES
            .iter()
            .any(|suffix| key.ends_with(suffix))
}

/// Раскладывает ключи по областям в порядке показа, без пустых областей.
pub fn group_keys<'a>(keys: impl IntoIterator<Item = &'a str>) -> Vec<(Group, Vec<&'a str>)> {
    let mut groups = Group::ALL.map(|group| (group, Vec::new()));
    for key in keys {
        let group = Group::of(key);
        if let Some((_, members)) = groups.iter_mut().find(|(known, _)| *known == group) {
            members.push(key);
        }
    }
    groups
        .into_iter()
        .filter(|(_, members)| !members.is_empty())
        .collect()
}
