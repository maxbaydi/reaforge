//! Картинки вне панелей: кнопки и фоны окон, прокрутка, клипы.

use catalog::{Format, ITEM_IMAGES, SCROLLBAR, Window, window_images};
use project::{Paint, Project, Role, Shape, color_key};

use super::Slot;
use crate::preset::{preset, window_preset};

/// Картинки вне панелей: любой теме нужны все, кроме тех, без которых REAPER
/// обходится.
pub(super) fn windows(project: &Project) -> impl Iterator<Item = Slot> {
    let art = &project.art;
    let known = window_images().map(|known| {
        let skin = art.window_skin(known.name);
        let is_own = |name: &str| art.window_skin(name).is_some() || art.images.contains_key(name);
        // Одной картинки из набора REAPER мало: остальные рисуются цветом места.
        let is_set = catalog::partners(known.name)
            .iter()
            .any(|name| is_own(name));
        let paint = |key: Option<&str>| {
            let color = key.and_then(color_key).map(|key| project.window_color(key));
            color.flatten().map(Paint::solid)
        };
        let place = catalog::place(known.name);
        // В одном виде с обычным фоном выделенный отличается цветом, а в своём —
        // красится этим видом.
        let worn = |name: &str| art.images.get(name).and_then(|own| own.skin.as_ref());
        let twin = known.name.strip_suffix("_sel");
        let is_alike = twin.is_some_and(|twin| worn(twin) == worn(known.name));
        let is_selected = known.window == Window::Keys && known.state() == "selected";
        let selected = is_selected.then_some(Paint::role(Role::Accent));
        Slot {
            image: known.name.to_owned(),
            format: known.format,
            element: String::new(),
            state: match known.format == Format::Backdrop && !is_alike {
                true => "normal",
                false => known.state(),
            },
            width: known.width,
            height: known.height,
            preset: window_preset(known.name),
            is_spare: known.is_extra && !is_own(known.name) && !is_set,
            base: art.base_of(known.name),
            under: paint(place.under),
            fill: paint(place.face).or(selected),
            line: paint(place.line),
            is_fixed: known.is_fixed(),
            skin: skin.cloned(),
            tail: matches!(known.format, Format::Thumb(_)),
        }
    });
    let scrollbar = Slot {
        image: SCROLLBAR.to_owned(),
        format: Format::Scrollbar,
        element: String::new(),
        state: "normal",
        width: 1.0,
        height: 1.0,
        preset: window_preset(SCROLLBAR),
        is_spare: false,
        base: None,
        under: None,
        fill: None,
        line: None,
        is_fixed: false,
        skin: None,
        tail: false,
    };
    known.chain([scrollbar]).chain(items(project))
}

/// Дорожка, цветом которой закрашены уголки клипа: соседние от неё почти не
/// отличаются.
const TRACK_BACKGROUND: &str = "col_tr1_bg";

/// Клипы. Без вида и своего рисунка REAPER обходится без этих картинок.
fn items(project: &Project) -> impl Iterator<Item = Slot> {
    let art = &project.art;
    let is_item = |skin: &project::Skin| matches!(skin.shape, Shape::Item(_));
    let has_look = art.skins.iter().any(is_item);
    let under = color_key(TRACK_BACKGROUND).and_then(|key| project.window_color(key));
    ITEM_IMAGES.into_iter().map(move |(state, image)| Slot {
        image: image.to_owned(),
        format: Format::Item,
        element: String::new(),
        state,
        width: 1.0,
        height: 1.0,
        preset: preset("", state),
        is_spare: !has_look && !art.images.contains_key(image),
        base: None,
        under: under.map(Paint::solid),
        fill: None,
        line: None,
        is_fixed: false,
        skin: None,
        tail: false,
    })
}
