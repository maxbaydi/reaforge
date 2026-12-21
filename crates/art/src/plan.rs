//! Какие картинки нужны теме и какого они размера.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Cursor;

use catalog::{
    FOLDER_INDENT, Format, HIDPI, ITEM_IMAGES, Kind, Panel, Property, SCROLLBAR, Window,
    window_images,
};
use image::{ImageFormat, RgbaImage};
use project::{
    Art, Element, Icon, Paint, Palette, PlateSkin, Project, Role, Scale, Shape, Value, color_key,
};

use crate::brush::{ArtError, Brush};
use crate::preset::{Preset, preset, window_preset, window_stem};
use crate::{Sprite, button, fader, item, knob, meter, plate, row, scrollbar};

/// Высота строки списка, если тема её не задала.
const ROW_HEIGHT: f32 = 18.0;
/// Начало имён картинок транспорта.
const TRANSPORT: &str = "transport_";
/// Шрифт надписей, если у темы нет своих.
const FONT: &str = "Segoe UI";

/// Картинка темы и место, для которого она рисуется.
#[derive(Clone, Debug, PartialEq)]
pub struct Slot {
    /// Имя файла без расширения.
    pub image: String,
    pub format: Format,
    /// Элемент справочника и его состояние.
    pub element: String,
    pub state: &'static str,
    /// Размер элемента при 100 %.
    pub width: f32,
    pub height: f32,
    preset: Preset,
    /// В файлы темы не попадает, но окно показывает: такой картинке можно дать
    /// вид.
    is_spare: bool,
    /// Картинка, оформление которой действует, пока своего нет.
    base: Option<&'static str>,
    /// Цвет под картинкой, если REAPER сам под ней ничего не рисует.
    pub(crate) under: Option<Paint>,
    /// Цвет фона, у которого нет ни вида, ни своего цвета.
    pub(crate) fill: Option<Paint>,
    /// Вид, если картинка не назвала свой.
    skin: Option<String>,
}

impl Slot {
    /// Такой картинки в файлах темы нет: оформление ей не задано, и без неё
    /// REAPER рисует то же самое.
    pub fn is_spare(&self) -> bool {
        self.is_spare
    }

    /// Горит ли кнопка: тогда её цвет — цвет лампы, а не вида.
    pub fn is_lit(&self) -> bool {
        self.preset.lamp.is_some()
    }

    /// Кнопка, состояние которой здесь нарисовано. Вне панелей её называет имя
    /// картинки.
    fn owner(&self) -> &str {
        match self.element.as_str() {
            "" => window_stem(&self.image),
            element => element,
        }
    }
}

/// Состояния той же кнопки с тем же знаком: новая иконка нужна им всем.
pub fn kin(slots: &[Slot], image: &str) -> Vec<String> {
    let Some(this) = slots.iter().find(|slot| slot.image == image) else {
        return Vec::new();
    };
    let is_kin = |slot: &&Slot| {
        let mine = (this.format, this.owner(), this.preset.icon);
        (slot.format, slot.owner(), slot.preset.icon) == mine
    };
    let kin = slots.iter().filter(is_kin);
    kin.map(|slot| slot.image.clone()).collect()
}

/// Имена картинок панели, а без неё — всего, что лежит вне панелей.
pub fn images(project: &Project, panel: Option<Panel>) -> BTreeSet<String> {
    match panel {
        Some(panel) => needed(project, panel).map(|slot| slot.image).collect(),
        None => windows(project).map(|slot| slot.image).collect(),
    }
}

/// Всё, от чего зависит вид картинок. Равные планы дают одинаковые картинки,
/// поэтому перерисовывать их нужно, только когда план изменился.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    slots: Vec<Slot>,
    art: Art,
    palette: Palette,
    font: String,
}

impl Plan {
    /// Картинки всей темы.
    pub fn new(project: &Project) -> Self {
        let mut known = BTreeSet::new();
        let mut slots: Vec<Slot> = Panel::ALL
            .into_iter()
            .flat_map(|panel| needed(project, panel))
            .chain(windows(project))
            .chain(indents(project))
            .collect();
        // Общую картинку определяет первый элемент, которому она нужна.
        slots.retain(|slot| known.insert(slot.image.clone()));
        Self {
            slots,
            art: project.art.clone(),
            palette: project.palette.clone(),
            font: project
                .fonts
                .first()
                .map_or(FONT, |font| font.face.as_str())
                .to_owned(),
        }
    }

    /// Картинки одной панели — такие же, как в плане всей темы.
    pub fn for_panel(project: &Project, panel: Panel) -> Self {
        Self::new(project).only(&images(project, Some(panel)))
    }

    /// Картинки вне панелей: тулбары, клипы, таблицы и прокрутка.
    pub fn for_windows(project: &Project) -> Self {
        Self::new(project).only(&images(project, None))
    }

    fn only(mut self, images: &BTreeSet<String>) -> Self {
        self.slots.retain(|slot| images.contains(&slot.image));
        self
    }

    pub fn slots(&self) -> &[Slot] {
        &self.slots
    }

    /// Картинки в одном масштабе по именам.
    pub fn sprites(&self, scale: Scale) -> Result<BTreeMap<String, Sprite>, ArtError> {
        let sprites = self.slots.iter().map(|slot| {
            let sprite = self.sprite(slot, scale)?;
            Ok((slot.image.clone(), sprite))
        });
        sprites.collect()
    }

    /// Файлы темы: путь внутри её папки и содержимое PNG.
    pub fn files(&self) -> Result<Vec<(String, Vec<u8>)>, ArtError> {
        let mut files = Vec::new();
        for scale in Scale::ALL {
            let folder = match scale {
                Scale::Normal => String::new(),
                _ => format!("{}/", scale.percent()),
            };
            for slot in self.slots.iter().filter(|slot| !slot.is_spare) {
                let name = &slot.image;
                let path = match (Storage::of(name), scale) {
                    (Storage::Folders, _) | (_, Scale::Normal) => format!("{folder}{name}"),
                    (Storage::Hidpi, Scale::Double) => format!("{name}{HIDPI}"),
                    (Storage::Hidpi | Storage::Single, _) => continue,
                };
                for (suffix, image) in self.sprite(slot, scale)?.files() {
                    files.push((format!("{path}{suffix}.png"), png(&image)));
                }
            }
        }
        Ok(files)
    }

    pub fn sprite(&self, slot: &Slot, scale: Scale) -> Result<Sprite, ArtError> {
        let factor = scale.factor();
        let pixels = |length: f32| ((length * factor).round() as u32).max(1);
        let images = &self.art.images;
        let base = slot.base.and_then(|base| images.get(base));
        let picture = images.get(&slot.image).or(base);
        let mut picture = picture.cloned().unwrap_or_default();
        if picture.skin.is_none() {
            picture.skin.clone_from(&slot.skin);
        }
        let brush = Brush {
            art: &self.art,
            palette: &self.palette,
            font: &self.font,
            image: &slot.image,
            picture,
            preset: slot.preset,
            width: pixels(slot.width),
            height: pixels(slot.height),
            factor,
        };
        match slot.format {
            Format::Button => button::draw(&brush),
            Format::Row => row::draw(&brush, slot.state),
            Format::Groove(axis) => fader::groove(&brush, axis),
            Format::Thumb(axis) => fader::thumb(&brush, axis),
            Format::Knob => {
                let from_center = matches!(slot.element.as_str(), "pan" | "width");
                knob::draw(&brush, from_center)
            }
            Format::Strip(axis) => meter::strip(&brush, axis),
            Format::Clip(axis) => meter::clip(&brush, axis),
            Format::Backdrop => plate::draw(&brush, slot),
            Format::Item => {
                let under = slot.under.unwrap_or(Paint::role(Role::Ground));
                item::draw(&brush, slot.state, under)
            }
            Format::Well => meter::well(&brush),
            Format::Scrollbar => scrollbar::draw(&brush),
        }
    }
}

/// Где REAPER ищет картинку для крупных экранов.
enum Storage {
    /// В папках `150` и `200`.
    Folders,
    /// В файле рядом, с окончанием имени.
    Hidpi,
    /// Нигде: картинка одна на все экраны.
    Single,
}

impl Storage {
    fn of(image: &str) -> Self {
        let mut items = window_images().filter(|known| known.window == Window::Items);
        match image {
            SCROLLBAR => Self::Single,
            _ if items.any(|known| known.name == image) => Self::Hidpi,
            _ => Self::Folders,
        }
    }
}

/// Картинки вне панелей: они нужны любой теме.
fn windows(project: &Project) -> impl Iterator<Item = Slot> {
    let buttons = window_images().map(|known| Slot {
        image: known.name.to_owned(),
        format: Format::Button,
        element: String::new(),
        state: "normal",
        width: known.width,
        height: known.height,
        preset: window_preset(known.name),
        is_spare: false,
        base: None,
        under: None,
        fill: None,
        skin: project.art.windows.get(&known.window).cloned(),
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
        skin: None,
    };
    buttons.chain([scrollbar]).chain(items(project))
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
        skin: None,
    })
}

/// Отступ трека внутри папки.
fn indents(project: &Project) -> impl Iterator<Item = Slot> {
    FOLDER_INDENT.into_iter().map(|image| Slot {
        image: image.to_owned(),
        format: Format::Backdrop,
        element: String::new(),
        state: "normal",
        width: project.settings.folder_indent as f32,
        height: 1.0,
        preset: preset("", "normal"),
        is_spare: false,
        base: None,
        under: None,
        fill: Some(project.settings.folder_shade),
        skin: None,
    })
}

/// Картинки элементов, которые есть на панели.
fn needed(project: &Project, panel: Panel) -> impl Iterator<Item = Slot> {
    let design = project.panels.get(&panel);
    let elements = design.into_iter().flat_map(|design| &design.elements);
    let elements = elements.flat_map(move |element| match catalog::element(panel, &element.id) {
        Some(known) => known_images(&project.art, panel, known, element),
        None => custom_image(panel, element).into_iter().collect(),
    });
    // Фон самой панели нужен, только если тема его задала, но тогда — сразу для
    // всех состояний: вместо недостающего REAPER рисует встроенный.
    let images = catalog::frame(panel).images;
    let is_set = |image: &catalog::Image| project.art.images.contains_key(image.name);
    let is_spare = !images.iter().any(is_set);
    let backgrounds = design.into_iter().flat_map(move |design| {
        images.iter().map(move |image| Slot {
            image: image.name.to_owned(),
            format: Format::Backdrop,
            element: String::new(),
            state: image.state,
            width: number(&design.style.props, Property::Width).unwrap_or(1.0),
            height: number(&design.style.props, Property::Height).unwrap_or(1.0),
            preset: preset("", image.state),
            is_spare,
            base: images.first().map(|first| first.name),
            // Под прозрачными углами REAPER оставил бы белый цвет.
            under: (!is_spare).then_some(Paint::role(Role::Ground)),
            fill: None,
            skin: None,
        })
    });
    elements.chain(backgrounds)
}

/// Цвет фона самой панели: у выделенной он свой.
fn frame_paint(art: &Art, panel: Panel, state: &str) -> Paint {
    let mut images = catalog::frame(panel).images.iter();
    let frame = images.find(|image| image.state == state);
    let picture = frame.and_then(|frame| art.images.get(frame.name));
    let own = picture.and_then(|picture| picture.face);
    let usual = || match picture.and_then(|picture| picture.skin.as_deref()) {
        Some(skin) => art.skin::<PlateSkin>(Some(skin)).face_of(state),
        None => PlateSkin::default().face_of(state),
    };
    own.unwrap_or_else(usual)
}

fn known_images(
    art: &Art,
    panel: Panel,
    known: &'static catalog::Element,
    element: &Element,
) -> Vec<Slot> {
    let props = &element.style.props;
    let row = number(props, Property::RowHeight).unwrap_or(ROW_HEIGHT);
    let wanted = wanted_fader(element);
    let slot = |image: &catalog::Image| {
        let format = image.format(known.kind)?;
        let is_list = matches!(
            known.kind,
            Kind::List | Kind::ParameterList | Kind::InnerList
        );
        // Под фонами полей транспорта REAPER ничего не рисует и не стирает
        // прошлый кадр, поэтому пустая прозрачная картинка хуже, чем никакая.
        let is_bare = format == Format::Backdrop && image.name.starts_with(TRANSPORT);
        // Картинка закрывает цвет, которым тема залила надпись, даже если сама
        // прозрачна.
        let is_filled = format == Format::Backdrop && has_background(element);
        let is_wanted = match (known.kind, format) {
            (Kind::Fader, Format::Knob) => wanted.1,
            (Kind::Fader, _) => wanted.0,
            _ => true,
        };
        let side = |side: Property| match is_list {
            true => row,
            false => number(props, side).unwrap_or(1.0),
        };
        is_wanted.then(|| Slot {
            image: image.name.to_owned(),
            format,
            element: element.id.clone(),
            state: image.state,
            width: side(Property::Width),
            height: side(Property::Height),
            preset: preset(known.id, image.state),
            is_spare: (is_bare || is_filled) && !art.images.contains_key(image.name),
            base: None,
            under: match (known.kind, props.get(&Property::Background)) {
                // Прозрачный фон секций микшера REAPER показывает белым.
                (Kind::Area, _) => Some(frame_paint(art, panel, image.state)),
                (_, Some(Value::Paint(paint))) if is_bare => Some(*paint),
                _ => is_bare.then_some(Paint::role(Role::Field)),
            },
            fill: None,
            skin: None,
        })
    };
    known.images.iter().filter_map(slot).collect()
}

/// Задан ли элементу цвет фона хотя бы одним правилом.
fn has_background(element: &Element) -> bool {
    let rules = element.style.rules.iter().map(|rule| &rule.set);
    let mut all = std::iter::once(&element.style.props).chain(rules);
    all.any(|props| props.contains_key(&Property::Background))
}

/// Нужны ли элементу картинки фейдера и ручки. Без указания темы REAPER
/// выбирает сам, по форме места.
fn wanted_fader(element: &Element) -> (bool, bool) {
    let base = number(&element.style.props, Property::Knob).unwrap_or(0.0);
    let rules = element.style.rules.iter();
    let modes: Vec<f32> = std::iter::once(base)
        .chain(rules.filter_map(|rule| number(&rule.set, Property::Knob)))
        .collect();
    (
        modes.iter().any(|mode| *mode <= 0.0),
        modes.iter().any(|mode| *mode >= 0.0),
    )
}

fn custom_image(panel: Panel, element: &Element) -> Option<Slot> {
    let custom = element.custom.as_ref().filter(|_| element.is_button())?;
    let props = &element.style.props;
    // Надпись пишет REAPER; кнопке без надписи нужен хоть какой-то знак.
    let icon = custom.text.is_empty().then_some(Icon::Star);
    Some(Slot {
        image: catalog::custom_image(panel, &element.id),
        format: Format::Button,
        element: element.id.clone(),
        state: "normal",
        width: number(props, Property::Width).unwrap_or(1.0),
        height: number(props, Property::Height).unwrap_or(1.0),
        preset: Preset { icon, lamp: None },
        is_spare: false,
        base: None,
        under: None,
        fill: None,
        skin: None,
    })
}

fn number(props: &project::Props, property: Property) -> Option<f32> {
    match props.get(&property) {
        Some(Value::Number(number)) => Some(*number),
        _ => None,
    }
}

/// Содержимое файла PNG.
pub fn png(image: &RgbaImage) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    image
        .write_to(&mut bytes, ImageFormat::Png)
        .expect("в память изображение пишется без ошибок");
    bytes.into_inner()
}
