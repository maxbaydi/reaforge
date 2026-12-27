//! Графика темы: виды, знаки и свои рисунки.
//!
//! REAPER берёт картинки по именам файлов, и одна картинка может служить
//! нескольким панелям. Поэтому рисунок принадлежит имени картинки, а не элементу.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use catalog::{
    CUSTOM_PREFIX, Format, ITEM_IMAGES, Panel, SCROLLBAR, Window, window_image, window_images,
};

use crate::names::named;
use crate::{FaderSkin, File, Paint, PlateSkin, Project, Skin, SkinKind};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Art {
    /// Первый вид каждого рода действует для всех картинок этого рода, у
    /// которых не назван другой.
    pub skins: Vec<Skin>,
    /// Имя картинки REAPER → чем она отличается от общего вида.
    pub images: BTreeMap<String, Picture>,
    /// Вид кнопок вне панелей. Без него действует общий.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub windows: BTreeMap<Window, String>,
    /// Набор иконок: рисунок, который заменяет встроенный знак везде.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub signs: BTreeMap<Icon, String>,
    /// Свои рисунки по имени файла.
    pub files: BTreeMap<String, File>,
    /// Авторы чужих рисунков: папка, в которой лежат файлы, → чьи они.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub credits: BTreeMap<String, Credit>,
}

/// Чьи рисунки взяты и на каких условиях.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Credit {
    pub title: String,
    pub author: String,
    pub license: String,
    pub link: String,
}

impl Art {
    /// Вид с этим именем, а без имени — первый вид нужного рода. Если такого в
    /// теме нет, действует вид по умолчанию.
    pub fn skin<S: SkinKind>(&self, id: Option<&str>) -> S {
        let mut suitable = self
            .skins
            .iter()
            .filter(|skin| id.is_none_or(|id| skin.id == id))
            .filter_map(|skin| S::of(&skin.shape));
        suitable.next().cloned().unwrap_or_default()
    }

    /// Вид, выбранный сразу всем кнопкам окна, в котором стоит эта.
    pub fn window_skin(&self, image: &str) -> Option<&String> {
        let known = window_image(image)?;
        let is_button = known.format == Format::Button;
        self.windows.get(&known.window).filter(|_| is_button)
    }

    /// Картинка, которую REAPER возьмёт вместо этой, если темы она не касается.
    /// Общий вид окна касается всех его кнопок.
    pub fn base_of(&self, image: &str) -> Option<&'static str> {
        match self.window_skin(image) {
            Some(_) => None,
            None => window_image(image)?.base,
        }
    }

    /// Тянется ли за движком с этой картинкой заливка. Свой рисунок движка её
    /// не отменяет: заливка идёт от вида.
    pub fn is_filled(&self, image: &str) -> bool {
        let picture = self.images.get(image);
        let skin = picture.and_then(|picture| picture.skin.as_deref());
        self.skin::<FaderSkin>(skin).filled
    }

    /// Цвет фона самой панели: у выделенной он свой.
    pub fn frame_paint(&self, panel: Panel, state: &str) -> Paint {
        let mut images = catalog::frame(panel).images.iter();
        let frame = images.find(|image| image.state == state);
        let picture = frame.and_then(|frame| self.images.get(frame.name));
        let own = picture.and_then(|picture| picture.face);
        let usual = || match picture.and_then(|picture| picture.skin.as_deref()) {
            Some(skin) => self.skin::<PlateSkin>(Some(skin)).face_of(state),
            None => PlateSkin::default().face_of(state),
        };
        own.unwrap_or_else(usual)
    }

    /// Добавляет рисунок и возвращает имя, под которым он записан. Другой
    /// рисунок с тем же именем остаётся: новый получает номер.
    pub fn add_file(&mut self, name: &str, file: File) -> String {
        let (stem, extension) = name.rsplit_once('.').unwrap_or((name, ""));
        let numbered = (2..).map(|number| format!("{stem} {number}.{extension}"));
        let mut names = std::iter::once(name.to_owned()).chain(numbered);
        let is_free = |name: &String| self.files.get(name).is_none_or(|known| *known == file);
        let name = names.find(is_free).unwrap_or_default();
        self.files.insert(name.clone(), file);
        name
    }

    /// Возвращает встроенные знаки вместо набора иконок.
    pub fn clear_signs(&mut self) {
        self.signs.clear();
        self.tidy();
    }

    /// Убирает рисунки, которые теме больше не нужны, и их авторов.
    pub fn tidy(&mut self) {
        let pictures = self.images.values();
        let used: BTreeSet<&str> = pictures
            .flat_map(Picture::files)
            .chain(self.signs.values().map(String::as_str))
            .collect();
        self.files.retain(|name, _| used.contains(name.as_str()));
        let folders: BTreeSet<&str> = self
            .files
            .keys()
            .filter_map(|name| Some(name.split_once('/')?.0))
            .collect();
        self.credits
            .retain(|folder, _| folders.contains(folder.as_str()));
    }
}

impl Project {
    /// Убирает оформление своих элементов, которых в теме больше нет: таких
    /// картинок REAPER не знает, и тему с ними было бы не применить.
    pub fn tidy_images(&mut self) {
        let left: BTreeSet<String> = self.own_images().map(|(image, _)| image).collect();
        let is_own = |image: &str| {
            let mut starts = Panel::ALL
                .iter()
                .map(|panel| catalog::custom_image(*panel, CUSTOM_PREFIX));
            starts.any(|start| image.starts_with(&start))
        };
        let images = &mut self.art.images;
        let before = images.len();
        images.retain(|image, _| left.contains(image) || !is_own(image));
        if images.len() < before {
            self.art.tidy();
        }
    }

    /// Имена картинок своих элементов. Без устройства — тех, которые картинку
    /// сейчас не показывают: оформление может понадобиться снова.
    pub(crate) fn own_images(&self) -> impl Iterator<Item = (String, Option<Format>)> {
        self.panels.iter().flat_map(|(panel, design)| {
            let own = design.elements.iter();
            let own = own.filter(|element| element.custom.is_some());
            own.map(|element| {
                let image = catalog::custom_image(*panel, &element.id);
                (image, element.image_format())
            })
        })
    }

    /// Все картинки, которые тема может задать: встроенные и свои кнопки.
    pub(crate) fn image_formats(&self) -> BTreeMap<String, Format> {
        let known = Panel::ALL.into_iter().flat_map(|panel| {
            let elements = catalog::elements(panel);
            elements.chain([catalog::frame(panel)]).flat_map(|element| {
                let images = element.images.iter();
                images
                    .filter_map(|image| Some((image.name.to_owned(), image.format(element.kind)?)))
            })
        });
        let custom = self
            .own_images()
            .filter_map(|(image, format)| Some((image, format?)));
        let windows = window_images().map(|image| (image.name.to_owned(), image.format));
        let scrollbar = (SCROLLBAR.to_owned(), Format::Scrollbar);
        let items = ITEM_IMAGES.map(|(_, name)| (name.to_owned(), Format::Item));
        known
            .chain(custom)
            .chain(windows)
            .chain([scrollbar])
            .chain(items)
            .collect()
    }
}

/// Чем картинка отличается от общего вида. Незаданное берётся из него.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Picture {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skin: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub glyph: Option<Glyph>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub face: Option<Paint>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ink: Option<Paint>,
    /// Готовый рисунок вместо вида.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<Drawing>,
}

impl Picture {
    /// Рисует картинку файлом. Остальные кадры прежнего рисунка остаются, а
    /// готовой картинкой REAPER она быть перестаёт: новый файл — один кадр.
    pub fn draw(&mut self, normal: String) {
        let drawing = self.file.get_or_insert_default();
        drawing.normal = normal;
        drawing.ready = None;
    }

    /// Рисунки из [`Art::files`], которые нужны этой картинке.
    pub fn files(&self) -> impl Iterator<Item = &str> {
        let glyph = match &self.glyph {
            Some(Glyph::File(file)) => Some(file.as_str()),
            _ => None,
        };
        glyph
            .into_iter()
            .chain(self.file.iter().flat_map(Drawing::files))
    }
}

/// Свой рисунок. Поля — имена из [`Art::files`].
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Drawing {
    pub normal: String,
    /// Без этих двух кадров кнопка под указателем светлеет, а нажатая темнеет.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hover: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pressed: Option<String>,
    /// Часть ручки, которая поворачивается; `normal` остаётся на месте.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pointer: Option<String>,
    /// `normal` — готовая картинка REAPER из другой темы: все её кадры сразу.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ready: Option<Ready>,
    /// Как рисунок фона ложится на своё место.
    #[serde(skip_serializing_if = "is_usual")]
    pub fit: Fit,
    /// Край фона, который REAPER не растягивает, в пикселях при 100 %.
    #[serde(skip_serializing_if = "is_usual")]
    pub edge: f32,
    /// Рисунок жёлоба тянется целиком. Обычно — одна его середина.
    #[serde(skip_serializing_if = "is_usual")]
    pub whole: bool,
}

fn is_usual<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

/// Как рисунок ложится на место с другими сторонами.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Fit {
    /// Растянут до краёв.
    #[default]
    Stretch,
    /// Виден целиком, стороны не искажены.
    Contain,
    /// Закрывает всё место, лишнее срезано.
    Cover,
    /// Повторяется в своём размере.
    Tile,
}

impl Fit {
    pub const ALL: [Self; 4] = [Self::Stretch, Self::Contain, Self::Cover, Self::Tile];
}

/// Готовая картинка REAPER: рисуется как есть, а не подгоняется под элемент.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ready {
    /// Во сколько раз картинка крупнее обычного размера: 1, 1.5 или 2.
    pub scale: f32,
    /// Края, которые REAPER не растягивает, в пикселях картинки: слева, сверху,
    /// справа, снизу. У движка фейдера — выступы тени.
    #[serde(default, skip_serializing_if = "is_whole")]
    pub edges: [u32; 4],
}

fn is_whole(edges: &[u32; 4]) -> bool {
    *edges == [0; 4]
}

impl Drawing {
    pub fn files(&self) -> impl Iterator<Item = &str> {
        let more = [&self.hover, &self.pressed, &self.pointer];
        let more = more.into_iter().flatten();
        std::iter::once(&self.normal)
            .chain(more)
            .map(String::as_str)
    }
}

/// Знак на кнопке. В файле — `none`, `icon:mute`, `text:M` или `file:moon.svg`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum Glyph {
    None,
    Icon(Icon),
    Text(String),
    /// Рисунок из [`Art::files`]; он перекрашивается в цвет знака.
    File(String),
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("ожидался знак icon:…, text:… или file:…, получено «{0}»")]
pub struct ParseGlyphError(String);

const NO_GLYPH: &str = "none";

impl fmt::Display for Glyph {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::None => write!(f, "{NO_GLYPH}"),
            Self::Icon(icon) => write!(f, "icon:{}", icon.name()),
            Self::Text(text) => write!(f, "text:{text}"),
            Self::File(name) => write!(f, "file:{name}"),
        }
    }
}

impl FromStr for Glyph {
    type Err = ParseGlyphError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let error = || ParseGlyphError(text.to_owned());
        match text.split_once(':') {
            Some(("icon", name)) => Icon::from_name(name).map(Self::Icon).ok_or_else(error),
            Some(("text", text)) => Ok(Self::Text(text.to_owned())),
            Some(("file", name)) => Ok(Self::File(name.to_owned())),
            None if text == NO_GLYPH => Ok(Self::None),
            _ => Err(error()),
        }
    }
}

impl TryFrom<String> for Glyph {
    type Error = ParseGlyphError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<Glyph> for String {
    fn from(glyph: Glyph) -> Self {
        glyph.to_string()
    }
}

named! {
    /// Встроенный знак.
    Icon {
        Mute = "mute",
        Solo = "solo",
        SoloSafe = "solo-safe",
        Record = "record",
        RecordAuto = "record-auto",
        RecordItem = "record-item",
        RecordLoop = "record-loop",
        NoRecord = "no-record",
        Input = "input",
        Output = "output",
        Speaker = "speaker",
        SpeakerAuto = "speaker-auto",
        Phase = "phase",
        Effects = "effects",
        InputEffects = "input-effects",
        Power = "power",
        Route = "route",
        Send = "send",
        Receive = "receive",
        SendReceive = "send-receive",
        Envelope = "envelope",
        Read = "read",
        Touch = "touch",
        Write = "write",
        Latch = "latch",
        Preview = "preview",
        Mono = "mono",
        Stereo = "stereo",
        FolderOpen = "folder-open",
        FolderClosed = "folder-closed",
        FolderEnd = "folder-end",
        RowsFull = "rows-full",
        RowsSmall = "rows-small",
        RowsTiny = "rows-tiny",
        Menu = "menu",
        Close = "close",
        Learn = "learn",
        Wave = "wave",
        Home = "home",
        End = "end",
        Stop = "stop",
        Play = "play",
        PlaySync = "play-sync",
        Pause = "pause",
        Repeat = "repeat",
        Beat = "beat",
        Clock = "clock",
        Star = "star",
        // Тулбары, клипы и таблицы.
        New = "new",
        Open = "open",
        Save = "save",
        Settings = "settings",
        Undo = "undo",
        Redo = "redo",
        Revert = "revert",
        Metronome = "metronome",
        Crossfade = "crossfade",
        Group = "group",
        RippleOne = "ripple-one",
        RippleAll = "ripple-all",
        Ripple = "ripple",
        MoveEnvelopes = "move-envelopes",
        Grid = "grid",
        Snap = "snap",
        SnapRelative = "snap-relative",
        Lock = "lock",
        Unlock = "unlock",
        Dock = "dock",
        Filter = "filter",
        Quantize = "quantize",
        Replace = "replace",
        ItemSelect = "item-select",
        TrackSelect = "track-select",
        PianoRoll = "piano-roll",
        NamedNotes = "named-notes",
        EventList = "event-list",
        Notation = "notation",
        Step = "step",
        Note = "note",
        Pool = "pool",
        Take = "take",
        Up = "up",
        Down = "down",
        Left = "left",
        Right = "right",
        Refresh = "refresh",
        Visible = "visible",
        Hidden = "hidden",
        Target = "target",
        Remove = "remove",
    }
}
