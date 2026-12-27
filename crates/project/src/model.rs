//! Устройство темы.

use std::collections::BTreeMap;

use catalog::{Flag, Format, Operator, Panel, Property, View};
use serde::{Deserialize, Serialize};
use theme_io::Font;

use crate::{Art, FontFile, Paint, Palette, Role, Value};

/// Сколько шрифтов может быть у темы: REAPER даёт 16 мест, а каждый шрифт
/// занимает по одному на масштаб.
pub const MAX_FONTS: usize = 5;

pub type Props = BTreeMap<Property, Value>;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Project {
    pub name: String,
    /// Свойство `font` ссылается на них номером от 1.
    pub fonts: Vec<Font>,
    /// Шрифты, взятые из файлов: имя шрифта → файл. REAPER их не читает — ему
    /// нужен установленный шрифт; файл показывает шрифт в редакторе.
    #[serde(rename = "font-files", skip_serializing_if = "BTreeMap::is_empty")]
    pub font_files: BTreeMap<String, FontFile>,
    pub palette: Palette,
    /// Ключ `.ReaperTheme` → цвет: всё, что тема красит вне панелей.
    pub colors: BTreeMap<String, Paint>,
    pub art: Art,
    pub settings: Settings,
    pub parameters: Vec<Parameter>,
    /// Настройка вида самого REAPER → имя её значения. Настройки, которых здесь
    /// нет, тема не трогает.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub reaper: BTreeMap<View, String>,
    pub panels: BTreeMap<Panel, Design>,
}

/// Размеры, которые REAPER ограничивает сам, в пикселях при 100 %.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Settings {
    /// Высоты трека: свёрнутый до полосы, малый, средний, полный.
    pub track_heights: [u32; 4],
    pub min_master_height: u32,
    pub min_mixer_height: u32,
    pub min_envelope_height: u32,
    /// Отступ трека внутри папки.
    pub folder_indent: u32,
    /// Цвет этого отступа поверх фона панели.
    pub folder_shade: Paint,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            track_heights: [4, 24, 48, 72],
            min_master_height: 72,
            min_mixer_height: 220,
            min_envelope_height: 24,
            folder_indent: 16,
            folder_shade: Paint::Role {
                role: Role::Ground,
                alpha: 0x80,
            },
        }
    }
}

/// Параметр, который пользователь темы меняет внутри REAPER.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Parameter {
    pub id: String,
    pub title: String,
    pub default: i32,
    pub min: i32,
    pub max: i32,
}

/// Оформление одной панели.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Design {
    /// Дополнительные макеты, кроме основного вида.
    pub layouts: Vec<String>,
    /// Свойства самой панели.
    #[serde(flatten)]
    pub style: Style,
    /// Элементы по слоям: первый лежит выше всех.
    pub elements: Vec<Element>,
    pub groups: Vec<Group>,
}

/// Базовые свойства и правила, которые их меняют.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Style {
    #[serde(skip_serializing_if = "Props::is_empty")]
    pub props: Props,
    /// Правила применяются по порядку: следующее сильнее предыдущего.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rules: Vec<Rule>,
}

/// Если выполнены все условия, свойства получают новые значения.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    pub when: Vec<Condition>,
    pub set: Props,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Condition {
    Layout(String),
    /// Размер панели, в пикселях при 100 %.
    Width(Operator, f32),
    Height(Operator, f32),
    /// Состояние включено (`true`) или выключено.
    Flag(Flag, bool),
    Parameter(String, Operator, i32),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Element {
    /// Имя из справочника или `custom.*`.
    pub id: String,
    /// Есть только у своих элементов.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom: Option<Custom>,
    #[serde(flatten)]
    pub style: Style,
}

impl Element {
    /// Своя кнопка с действием: у неё есть картинка.
    pub fn is_button(&self) -> bool {
        self.image_format() == Some(Format::Button)
    }

    /// Рисунок или надпись на рисунке: действия нет, и мышь его не замечает.
    pub fn is_picture(&self) -> bool {
        self.image_format() == Some(Format::Backdrop)
    }

    /// Устройство картинки своего элемента. `None` — у него её нет.
    pub fn image_format(&self) -> Option<Format> {
        let custom = self.custom.as_ref()?;
        match (custom.action.is_empty(), custom.picture) {
            (false, _) => Some(Format::Button),
            (true, true) => Some(Format::Backdrop),
            (true, false) => None,
        }
    }
}

/// Элемент, которого нет в REAPER: надпись, рисунок или кнопка с действием.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Custom {
    pub text: String,
    /// Номер или имя действия REAPER. Пусто — это надпись.
    pub action: String,
    /// Подсказка для экранного диктора.
    pub hint: String,
    /// Под надписью или вместо неё лежит рисунок. У кнопки он есть всегда.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub picture: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Flow {
    Row,
    Column,
}

/// Ряд или колонка. Скрытый элемент освобождает место соседям.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Group {
    pub id: String,
    pub flow: Flow,
    /// Имена элементов и вложенных групп по порядку.
    pub items: Vec<String>,
    #[serde(flatten)]
    pub style: Style,
}
