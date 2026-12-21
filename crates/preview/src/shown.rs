//! Какую из картинок элемента REAPER показывает в этом состоянии.

use std::collections::BTreeSet;

use catalog::{Flag, Image, Kind, Panel};
use walter::Area;

use crate::State;

/// Имя картинки кнопки или фона текста. `None` — в этом состоянии её нет или
/// элемент состоит из нескольких картинок, как фейдер.
pub(crate) fn image(panel: Panel, id: &str, area: Area, state: &State) -> Option<&'static str> {
    let element = catalog::element(panel, id)?;
    if !matches!(
        element.kind,
        Kind::Button | Kind::Text | Kind::PlainText | Kind::StatusText | Kind::Area
    ) {
        return None;
    }
    let images = turned(element.images, area);
    let find = |wanted: &str| images.iter().find(|image| plain(image.state) == wanted);
    // Первым в справочнике стоит обычное состояние. Кнопка, у которой его нет,
    // на обычном треке не рисуется.
    let usual = images.first().filter(|image| plain(image.state) != "on");
    let current = wanted(id, state).and_then(find).or(usual)?;
    let is_lit = |image: &&&Image| art::is_lit(id, image.state);
    let is_on = state.lit || state.on.contains(&id);
    let lit = match is_on && !is_lit(&current) {
        true => images.iter().find(is_lit),
        false => None,
    };
    Some(lit.unwrap_or(current).name)
}

/// Картинки для вытянутого вверх элемента, если они у него отдельные.
fn turned(images: &'static [Image], area: Area) -> Vec<&'static Image> {
    let is_vertical = |image: &&Image| image.state.ends_with(VERTICAL);
    let tall = area.bottom - area.top > area.right - area.left;
    let has_vertical = images.iter().any(|image| is_vertical(&image));
    let wanted = tall && has_vertical;
    images
        .iter()
        .filter(|image| is_vertical(image) == wanted)
        .collect()
}

const VERTICAL: &str = "-vertical";

fn plain(state: &str) -> &str {
    state.strip_suffix(VERTICAL).unwrap_or(state)
}

/// Состояния трека, у которых есть своя картинка: элемент, состояние трека и
/// состояние картинки.
const PICTURED: [(&str, Flag, &str); 10] = [
    ("folder", Flag::Folder, "on"),
    ("folder", Flag::FolderEnd, "last"),
    ("recarm", Flag::Armed, "on"),
    ("recmon", Flag::Armed, "on"),
    ("fx", Flag::HasEffects, "on"),
    ("fxbyp", Flag::HasEffects, "on"),
    ("io", Flag::HasSends, "send"),
    ("trackidx", Flag::Selected, "selected"),
    ("label", Flag::Selected, "selected"),
    ("extmixer.position", Flag::Selected, "selected"),
];
/// Погасший индикатор трека с включённой записью окрашен иначе.
const METER: &str = "meter";

fn wanted(id: &str, state: &State) -> Option<&'static str> {
    let mut suitable = PICTURED
        .iter()
        .filter(|(known, flag, _)| *known == id && state.flags.contains(flag));
    suitable.next().map(|(.., picture)| *picture)
}

/// Состояния трека, у которых есть свой фон панели.
const FRAMED: [Flag; 2] = [Flag::Folder, Flag::Selected];

/// Картинка фона самой панели.
pub(crate) fn frame(panel: Panel, flags: &BTreeSet<Flag>) -> &'static str {
    let images = catalog::frame(panel).images;
    let states: &[&str] = match FRAMED.map(|flag| flags.contains(&flag)) {
        [true, true] => &["folder-selected", "selected"],
        [true, false] => &["folder"],
        [false, true] => &["selected"],
        [false, false] => &[],
    };
    let find = |state: &&str| images.iter().find(|image| image.state == *state);
    // У мастера и транспорта состояний меньше.
    let image = states.iter().find_map(find).unwrap_or(&images[0]);
    image.name
}

/// Состояния, от которых зависят картинки элемента, а без имени — фон самой
/// панели.
pub(crate) fn flags(panel: Panel, id: &str) -> impl Iterator<Item = Flag> {
    let usual = catalog::frame(panel).images[0].name;
    let framed = FRAMED
        .into_iter()
        .filter(move |flag| id.is_empty() && frame(panel, &BTreeSet::from([*flag])) != usual);
    let pictured = PICTURED.iter().filter(move |(known, ..)| *known == id);
    let meter = (id == METER).then_some(Flag::Armed);
    pictured
        .map(|(_, flag, _)| *flag)
        .chain(meter)
        .chain(framed)
        .filter(move |flag| flag.test(panel).is_some())
}
