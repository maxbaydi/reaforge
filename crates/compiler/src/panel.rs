//! Раскладка одной панели.

use std::array;
use std::collections::BTreeMap;

use catalog::{Format, Kind, Panel, Property, Unit};
use project::{
    Art, Design, Element, MAX_FONTS, Paint, Palette, Project, Props, Scale, Style, Value,
};

use crate::text::{SLOTS, guarded, guards, list, number};
use crate::{cover, extra, marks};

/// Свойства атрибута и их места в списке координат.
pub(crate) type Table = Vec<(Property, usize)>;

/// Видимость элемента, у которого она зависит от правил.
const VISIBLE_VARIABLE: &str = "rf_on";

/// Насколько правила изменили размер панели: ширина, высота и они же ещё раз.
const RESIZED_VARIABLE: &str = "rf_z";

/// Область дополнительных секций микшера. Чтобы её место задавала тема,
/// REAPER нужен ещё и режим.
pub(crate) const EXTENDED_MIXER: &str = "extmixer.position";
const EXTENDED_MIXER_MODE: &str = "extmixer.mode";

/// Команды раскладки панели. Проект должен быть проверен.
pub(crate) fn source(
    project: &Project,
    design: &Design,
    panel: Panel,
    layout: Option<&str>,
    scale: Scale,
) -> String {
    let extended = extra::extended(project, panel, design);
    let mut writer = Writer {
        palette: &project.palette,
        art: &project.art,
        design: &extended.design,
        covers: &extended.covers,
        marks: &extended.marks,
        panel,
        layout,
        scale,
        text: String::new(),
    };
    writer.panel();
    writer.text
}

pub(crate) struct Writer<'a> {
    palette: &'a Palette,
    art: &'a Art,
    pub design: &'a Design,
    /// Накладки фейдеров с заливкой и фейдер каждой.
    covers: &'a BTreeMap<String, cover::Cover>,
    /// Цифры шкалы рядом с индикаторами.
    marks: &'a BTreeMap<String, marks::Place>,
    panel: Panel,
    layout: Option<&'a str>,
    scale: Scale,
    text: String,
}

impl Writer<'_> {
    fn panel(&mut self) {
        let design = self.design;
        self.line(format!("clear {}.*", self.panel.prefix()));
        self.attributes("", catalog::frame(self.panel).kind, &design.style, |_| true);
        self.resized();
        for element in &design.elements {
            if element.id == EXTENDED_MIXER {
                self.set(&catalog::name(self.panel, EXTENDED_MIXER_MODE, ""), "[1]");
            }
            if let Some(kind) = catalog::kind(self.panel, &element.id) {
                let is_covered = self.is_covered(element);
                let kept = |property| !is_covered || property != Property::Background;
                self.attributes(&element.id, kind, &element.style, kept);
            }
        }
        let grouped: Vec<&str> = design
            .groups
            .iter()
            .flat_map(|group| group.items.iter().map(String::as_str))
            .collect();
        for (index, group) in design.groups.iter().enumerate() {
            if !grouped.contains(&group.id.as_str()) {
                self.root_group(index);
            }
        }
        for element in &design.elements {
            let placed = catalog::kind(self.panel, &element.id).is_some_and(Kind::is_placed);
            let is_added =
                self.covers.contains_key(&element.id) || self.marks.contains_key(&element.id);
            if placed && !is_added && !grouped.contains(&element.id.as_str()) {
                let name = self.name(&element.id);
                self.place(&name, &element.style);
                self.hide(&name, &element.style);
            }
        }
        // Накладке нужно место фейдера: она идёт после всех остальных.
        for element in &design.elements {
            if let Some(cover) = self.covers.get(&element.id) {
                let (name, fader) = (self.name(&element.id), self.name(&cover.fader));
                self.set(&name, cover::area(self.panel, &fader, cover.zone));
                self.hide(&name, &element.style);
            }
        }
        // Цифре шкалы нужно место индикатора.
        let factor = self.scale.factor();
        let mut measured = "";
        for element in &design.elements {
            if let Some(place) = self.marks.get(&element.id) {
                let (name, meter) = (self.name(&element.id), self.name(&place.meter));
                if measured != place.meter {
                    measured = &place.meter;
                    for step in place.height(&self.name("size"), &meter) {
                        self.set(marks::HEIGHT_VARIABLE, step);
                    }
                }
                self.set(&name, place.area(&meter, factor));
                self.set(&name, format!("{} [0] .", place.is_low(factor)));
                self.hide(&name, &element.style);
            }
        }
    }

    pub fn name(&self, id: &str) -> String {
        catalog::name(self.panel, id, "")
    }

    pub fn line(&mut self, line: impl AsRef<str>) {
        self.text.push_str(line.as_ref());
        self.text.push('\n');
    }

    pub fn set(&mut self, name: &str, value: impl AsRef<str>) {
        self.line(format!("set {name} {}", value.as_ref()));
    }

    /// Лежит ли под текстом элемента картинка. Цветом фона REAPER подкрасил бы
    /// её, хотя сам цвет под картинкой не виден.
    fn is_covered(&self, element: &Element) -> bool {
        let known = catalog::element(self.panel, &element.id);
        known.is_some_and(|known| {
            let mut formats = known.images.iter().map(|image| {
                let is_own = self.art.images.contains_key(image.name);
                (is_own, image.format(known.kind))
            });
            // Пустой фон в тему не попадает, а кнопка с текстом рисуется всегда.
            formats.any(|(is_own, format)| is_own || format == Some(Format::Button))
        })
    }

    /// Всё, кроме места: цвета, шрифты, отступы и прочее оформление. `kept`
    /// отбирает свойства, которые нужны теме.
    fn attributes(&mut self, id: &str, kind: Kind, style: &Style, kept: impl Fn(Property) -> bool) {
        let mut tables: BTreeMap<&str, Table> = BTreeMap::new();
        let slots = kind.slots().filter(|(_, slot)| !slot.attribute.is_empty());
        for (property, slot) in slots.filter(|(property, _)| kept(*property)) {
            let table = tables.entry(slot.attribute).or_default();
            table.push((property, slot.index));
        }
        for (attribute, table) in tables {
            // Незаданное оформление остаётся на усмотрение REAPER.
            if mentions(style, &table) {
                let name = catalog::name(self.panel, id, attribute);
                self.vector(&name, style, &table, &Props::new(), false);
            }
        }
    }

    /// Координаты элемента или группы, которые стоят на панели сами по себе.
    pub fn place(&mut self, name: &str, style: &Style) {
        let table = Kind::Group.slots();
        let table: Table = table
            .map(|(property, slot)| (property, slot.index))
            .collect();
        self.vector(name, style, &table, &Props::new(), true);
        if self.is_resized() {
            let sides = format!("[{name}{{4}} {name}{{5}} {name}{{6}} {name}{{7}}]");
            let starts = format!("[0 0 {name}{{4}} {name}{{5}}]");
            self.set(
                name,
                format!("+ {name} * - {sides} {starts} {RESIZED_VARIABLE}"),
            );
        }
    }

    /// REAPER отсчитывает привязку от размера панели после правил, а координаты
    /// в проекте заданы для базового. Разница запоминается, чтобы элементы
    /// сдвинулись так же, как при перетаскивании края панели.
    fn resized(&mut self) {
        if !self.is_resized() {
            return;
        }
        let props = &self.design.style.props;
        let base = [Property::Width, Property::Height].map(|side| match props.get(&side) {
            Some(Value::Number(length)) => number(self.pixels(*length)),
            _ => number(0.0),
        });
        let size = catalog::name(self.panel, "", "size");
        self.set(
            RESIZED_VARIABLE,
            format!(
                "- [{size}{{0}} {size}{{1}} {size}{{0}} {size}{{1}}] [{0} {1} {0} {1}]",
                base[0], base[1]
            ),
        );
    }

    /// Меняют ли правила размер панели.
    fn is_resized(&self) -> bool {
        let sides = [Property::Width, Property::Height];
        let mut rules = self.design.style.rules.iter();
        rules.any(|rule| sides.iter().any(|side| rule.set.contains_key(side)))
    }

    /// Прячет элемент, когда правила делают его невидимым.
    fn hide(&mut self, name: &str, style: &Style) {
        if self.visibility(VISIBLE_VARIABLE, style) {
            self.set(name, format!("{VISIBLE_VARIABLE}{{0}}==0 [0] ."));
        }
    }

    /// Записывает видимость в переменную. `false` — элемент виден всегда, и
    /// переменная не нужна.
    pub fn visibility(&mut self, variable: &str, style: &Style) -> bool {
        let table = vec![(Property::Visible, 0)];
        let needed = mentions(style, &table);
        if needed {
            let shown = Props::from([(Property::Visible, Value::Flag(true))]);
            self.vector(variable, style, &table, &shown, false);
        }
        needed
    }

    /// Список координат: базовые значения, затем правила по порядку. Правило
    /// меняет только свои места, остальные берёт из прежнего значения.
    ///
    /// `edges` — это прямоугольник на панели: при масштабировании округляются
    /// его края, а не размер, иначе между соседями появятся щели.
    pub fn vector(
        &mut self,
        name: &str,
        style: &Style,
        table: &Table,
        defaults: &Props,
        edges: bool,
    ) {
        let mut base = defaults.clone();
        base.extend(
            style
                .props
                .iter()
                .map(|(property, value)| (*property, *value)),
        );
        let mut slots: [String; SLOTS] = array::from_fn(|_| "0".to_owned());
        self.fill(&mut slots, table, &base, &base, edges);
        self.set(name, list(&slots));

        for rule in &style.rules {
            if !table
                .iter()
                .any(|(property, _)| rule.set.contains_key(property))
            {
                continue;
            }
            let Some(guards) = guards(rule, self.panel, self.layout, self.scale) else {
                continue;
            };
            let mut slots: [String; SLOTS] = array::from_fn(|_| name.to_owned());
            self.fill(&mut slots, table, &rule.set, &base, edges);
            self.set(name, guarded(&guards, list(&slots)));
        }
    }

    fn fill(
        &self,
        slots: &mut [String; SLOTS],
        table: &Table,
        props: &Props,
        base: &Props,
        edges: bool,
    ) {
        for &(property, index) in table {
            let Some(value) = props.get(&property) else {
                continue;
            };
            let start = match property {
                Property::Width if edges => Some(Property::X),
                Property::Height if edges => Some(Property::Y),
                _ => None,
            };
            let start = start.and_then(|start| props.get(&start).or(base.get(&start)));
            let written = match (value, start) {
                (Value::Number(length), Some(Value::Number(start))) => {
                    vec![number(self.pixels(start + length) - self.pixels(*start))]
                }
                _ => self.value(property, value),
            };
            for (slot, text) in slots[index..].iter_mut().zip(written) {
                *slot = text;
            }
        }
    }

    fn pixels(&self, value: f32) -> f32 {
        (value * self.scale.factor()).round()
    }

    /// Запись значения: одно место или четыре у цвета.
    fn value(&self, property: Property, value: &Value) -> Vec<String> {
        match *value {
            Value::Flag(flag) => vec![number(f32::from(u8::from(flag)))],
            Value::Number(value) => vec![number(match property.unit() {
                Unit::Pixels => self.pixels(value),
                Unit::Font => value + first_font(self.scale) as f32,
                _ => value,
            })],
            Value::Paint(paint) => match (paint, self.palette.rgba(paint)) {
                // Нулевую непрозрачность REAPER понимает как «не задана» и красит
                // сплошным. Невидимый цвет для него — только четыре нуля.
                (Paint::Track { alpha: 0 }, _) | (_, Some([_, _, _, 0])) => {
                    vec![number(0.0); 4]
                }
                (Paint::Track { alpha }, _) => vec![
                    "trackcolor_r".to_owned(),
                    "trackcolor_g".to_owned(),
                    "trackcolor_b".to_owned(),
                    alpha.to_string(),
                ],
                (_, color) => color
                    .unwrap_or_default()
                    .map(|part| part.to_string())
                    .to_vec(),
            },
        }
    }
}

/// Сколько мест шрифтов заняли меньшие масштабы.
pub(crate) fn first_font(scale: Scale) -> usize {
    let index = Scale::ALL.iter().position(|known| *known == scale);
    index.unwrap_or(0) * MAX_FONTS
}

/// Задаёт ли оформление хоть одно свойство из таблицы.
fn mentions(style: &Style, table: &Table) -> bool {
    let sets = style.rules.iter().map(|rule| &rule.set);
    let mut props = std::iter::once(&style.props).chain(sets);
    props.any(|props| {
        table
            .iter()
            .any(|(property, _)| props.contains_key(property))
    })
}
