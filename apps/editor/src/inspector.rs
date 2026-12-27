//! Свойства выделенного: элемента, группы или самой панели.

use catalog::{Kind, Panel, Property};
use dioxus::prelude::*;
use project::{Custom, Design, Flow, Style, Value};

use crate::editor::editor;
use crate::fields::{CheckField, SelectField, TextField};
use crate::input::Input;
use crate::more::More;
use crate::names;
use crate::property::{HoldField, PropertyRow, Shown};
use crate::rules::Rules;
use crate::text::t;
use crate::tools::Tools;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Section {
    Place,
    Group,
    Frame,
    Text,
    Fader,
    List,
    Meter,
}

impl Section {
    const ALL: [Self; 7] = [
        Self::Place,
        Self::Group,
        Self::Frame,
        Self::Text,
        Self::Fader,
        Self::List,
        Self::Meter,
    ];

    fn title(self) -> &'static str {
        match self {
            Self::Place => t("Место", "Place"),
            Self::Group => t("Содержимое группы", "Group content"),
            Self::Frame => t("Размеры панели", "Panel size"),
            Self::Text => t("Текст", "Text"),
            Self::Fader => t("Фейдер и ручка", "Fader and knob"),
            Self::List => t("Список", "List"),
            Self::Meter => t("Индикатор", "Meter"),
        }
    }

    /// Заголовок для свойств, которые лежат под «Дополнительно».
    fn rest_title(self) -> &'static str {
        match self {
            Self::Place => t("Привязка и растяжение", "Anchoring and stretching"),
            Self::Text => t("Отступы текста", "Text margins"),
            _ => self.title(),
        }
    }

    /// Сколько первых свойств раздела — главные.
    fn main(self) -> usize {
        match self {
            Self::Place => 5,
            Self::Text => 3,
            Self::Group | Self::Fader | Self::List => 1,
            Self::Meter => 2,
            Self::Frame => 0,
        }
    }

    /// Свойства раздела. Привязки краёв показаны отдельно, двумя списками.
    fn properties(self) -> &'static [Property] {
        use Property as P;
        match self {
            Self::Place => &[
                P::Visible,
                P::X,
                P::Y,
                P::Width,
                P::Height,
                P::Grow,
                P::Stretch,
            ],
            Self::Group => &[P::Gap, P::CrossAlign],
            Self::Frame => &[
                P::MinWidth,
                P::MinHeight,
                P::MaxWidth,
                P::MaxHeight,
                P::DockedHeight,
                P::SiblingIndent,
                P::ChildIndent,
            ],
            Self::Text => &[
                P::Color,
                P::Background,
                P::Font,
                P::Align,
                P::MarginLeft,
                P::MarginTop,
                P::MarginRight,
                P::MarginBottom,
            ],
            Self::Fader => &[P::Knob, P::Pointer, P::ZeroLine],
            Self::List => &[
                P::RowHeight,
                P::LineSpacing,
                P::MinColumn,
                P::MaxColumn,
                P::ColumnGap,
                P::ScrollbarWidth,
                P::ScrollbarGap,
                P::ScrollButton,
                P::InstanceAlign,
                P::ShowParameters,
                P::ShowEffects,
                P::ShowSends,
            ],
            Self::Meter => &[
                P::Marks,
                P::MarksWidth,
                P::ChannelFit,
                P::ChannelGap,
                P::ReductionWidth,
                P::ReductionGap,
                P::RmsSize,
                P::RmsGap,
                P::Readout,
                P::ReadoutClip,
                P::RmsReadout,
                P::ScaleLitTop,
                P::ScaleLitTopShadow,
                P::ScaleLitBottom,
                P::ScaleLitBottomShadow,
                P::ScaleUnlitTop,
                P::ScaleUnlitTopShadow,
                P::ScaleUnlitBottom,
                P::ScaleUnlitBottomShadow,
                P::InputText,
                P::InputBox,
                P::InputBorder,
            ],
        }
    }
}

#[component]
pub fn Inspector() -> Element {
    let editor = editor();
    let selection = editor.selection.read();
    let (panel, design) = (editor.panel(), editor.design());
    // Элемент могли убрать отменой: тогда показывается панель.
    let known = selection
        .iter()
        .filter(|id| editing::style(&design, id).is_some());
    let known: Vec<String> = known.cloned().collect();
    let title = match known.as_slice() {
        [] => names::panel(panel).to_owned(),
        [id] => names::item(&design, panel, id),
        many => format!("{}: {}", t("Выделено", "Selected"), many.len()),
    };
    rsx! {
        h1 { class: "subject", "{title}" }
        // Несколько элементов вместе только выравнивают и собирают.
        if known.len() > 1 {
            Tools { ids: known.clone() }
        }
        if known.len() < 2 {
            Properties { id: known.first().cloned().unwrap_or_default(), panel, design }
        }
    }
}

pub fn kind(design: &Design, panel: Panel, id: &str) -> Kind {
    let is_group = design.groups.iter().any(|group| group.id == id);
    let element = match id {
        "" => Some(catalog::frame(panel).kind),
        _ if is_group => Some(Kind::Group),
        id => catalog::kind(panel, id),
    };
    // Неизвестному элементу свойства не положены: о нём сообщит проверка.
    element.unwrap_or(Kind::Tint)
}

/// Есть ли сейчас смысл в свойстве. Шрифт, цвет и место нужны индикатору,
/// только пока рядом с ним стоят цифры, а своему элементу — пока на нём есть
/// надпись.
pub fn is_needed(kind: Kind, style: &Style, own: Option<&Custom>, property: Property) -> bool {
    let is_for_text = matches!(
        property,
        Property::Color
            | Property::Font
            | Property::Align
            | Property::MarginLeft
            | Property::MarginTop
            | Property::MarginRight
            | Property::MarginBottom
    );
    if is_for_text && own.is_some_and(|custom| custom.text.is_empty()) {
        return false;
    }
    let side = style.props.get(&Property::Marks);
    let has_marks = matches!(side, Some(Value::Number(side)) if *side != 0.0);
    let is_for_marks = matches!(
        property,
        Property::Font | Property::Color | Property::MarksWidth
    );
    has_marks || !(kind.is_meter() && is_for_marks)
}

#[component]
fn Properties(id: String, panel: Panel, design: Design) -> Element {
    let editor = editor();
    let view = editor.view.read();
    let kind = kind(&design, panel, &id);
    let Some(style) = editing::style(&design, &id) else {
        return rsx! {};
    };
    let title = names::item(&design, panel, &id);
    let is_inside = editing::parent(&design, &id).is_some();
    let group = design.groups.iter().find(|group| group.id == id);
    let own = design.elements.iter().find(|element| element.id == id);
    let own = own.and_then(|element| element.custom.clone());
    let rule = (editor.rule)().filter(|rule| *rule < style.rules.len());
    let is_shown = |property: Property| match property {
        // Доля места и растяжение что-то значат только внутри группы.
        Property::Grow | Property::Stretch => is_inside && kind.accepts(property),
        _ if !is_needed(kind, style, own.as_ref(), property) => false,
        // Выравнивание группы — вдоль неё; у текста и списка — внутри строки.
        _ => kind.accepts(property),
    };
    let sections = |is_main: bool| {
        Section::ALL.map(|section| {
            let (main, rest) = section.properties().split_at(section.main());
            let part = if is_main { main } else { rest };
            let shown = part.iter().copied();
            let shown: Vec<Property> = shown.filter(|property| is_shown(*property)).collect();
            (section, shown)
        })
    };
    let row = |property: Property| {
        rsx! {
            PropertyRow {
                key: "{property:?}",
                id: id.clone(),
                property,
                is_inside,
                is_track: panel.is_track(),
                shown: Shown::new(style, &view, rule, property),
            }
        }
    };
    let area = editor.areas.read().get(&id).filter(|_| !is_inside);
    let holds = area.filter(|_| kind.is_placed() && rule.is_none());
    rsx! {
        if let Some(custom) = own.clone() {
            OwnPart { id: id.clone(), custom }
        }
        if let Some(group) = group {
            section {
                label { class: "field",
                    span { {t("Имя группы", "Group name")} }
                    Input {
                        name: t("Имя группы", "Group name"),
                        value: "{title}",
                        // Имя меняется целиком: недописанное может быть занято.
                        onchange: {
                            let id = id.clone();
                            move |name: String| rename(&id, &name)
                        },
                    }
                }
                SelectField {
                    name: t("Направление", "Direction"),
                    options: vec![t("Ряд", "Row").to_owned(), t("Колонка", "Column").to_owned()],
                    chosen: Some(usize::from(group.flow == Flow::Column)),
                    onchange: {
                        let id = id.clone();
                        move |index| {
                            let flow = if index == 0 { Flow::Row } else { Flow::Column };
                            editor.change_design(|design| {
                                let group = design.groups.iter_mut().find(|group| group.id == id);
                                if let Some(group) = group {
                                    group.flow = flow;
                                }
                            });
                        }
                    },
                }
            }
        }
        for (section , properties) in sections(true) {
            if !properties.is_empty() {
                section { key: "{section:?}",
                    h2 { {section.title()} }
                    for property in properties {
                        {row(property)}
                    }
                }
            }
        }
        More {
            if !id.is_empty() {
                Tools { ids: vec![id.clone()] }
            }
            for (section , properties) in sections(false) {
                if !properties.is_empty() || section == Section::Place && holds.is_some() {
                    section { key: "{section:?}",
                        h2 { {section.rest_title()} }
                        for property in properties {
                            {row(property)}
                        }
                        if section == Section::Place && let Some(area) = holds {
                            for flow in [Flow::Row, Flow::Column] {
                                HoldField {
                                    key: "{flow:?}",
                                    id: id.clone(),
                                    area,
                                    flow,
                                    hold: editing::hold(&design, &id, &view, flow),
                                }
                            }
                        }
                    }
                }
            }
            Rules { id: id.clone(), rules: style.rules.clone() }
        }
    }
}

fn rename(id: &str, name: &str) {
    let editor = editor();
    let mut is_renamed = false;
    editor.change_design(|design| is_renamed = editing::rename_group(design, id, name));
    if is_renamed {
        editor.select(vec![name.trim().to_owned()]);
    }
}

/// Надпись и действие своего элемента.
#[component]
fn OwnPart(id: String, custom: Custom) -> Element {
    let edit = move |change: &dyn Fn(&mut Custom)| {
        let editor = editor();
        editor.continue_design(&format!("{id} custom"), |design| {
            let element = design.elements.iter_mut().find(|element| element.id == id);
            if let Some(custom) = element.and_then(|element| element.custom.as_mut()) {
                change(custom);
            }
        });
    };
    let (set_text, set_action) = (edit.clone(), edit.clone());
    let (set_picture, set_hint) = (edit.clone(), edit);
    rsx! {
        section {
            TextField {
                name: t("Надпись", "Text"),
                value: custom.text.clone(),
                onchange: move |text: String| set_text(&|custom| custom.text.clone_from(&text)),
            }
            TextField {
                name: t("Действие REAPER", "REAPER action"),
                placeholder: t("номер, например 40605", "ID, for example 40605"),
                value: custom.action.clone(),
                onchange: move |action: String| {
                    set_action(&|custom| action.trim().clone_into(&mut custom.action));
                },
            }
            if custom.action.is_empty() {
                CheckField {
                    name: t("Рисунок под надписью", "Picture under the text"),
                    value: custom.picture,
                    onchange: move |is_shown| {
                        set_picture(&|custom| custom.picture = is_shown);
                        editor().finish();
                    },
                }
            } else {
                TextField {
                    name: t("Подсказка", "Hint"),
                    value: custom.hint.clone(),
                    onchange: move |hint: String| set_hint(&|custom| custom.hint.clone_from(&hint)),
                }
            }
        }
    }
}
