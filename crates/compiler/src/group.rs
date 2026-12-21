//! Ряды и колонки.
//!
//! WALTER знает только координаты и привязку краёв, поэтому группа считается
//! его же арифметикой при каждом изменении панели. Свободное место вдоль
//! группы делится между элементами, у каждого края — своя доля: от неё зависит
//! и место при базовом размере, и привязка, то есть движение вслед за панелью.

use catalog::Property;
use project::{Flow, Props, Style, Value};

use crate::panel::{Table, Writer};

/// Места в переменной элемента группы.
const GROW: usize = 4;
const STRETCH: usize = 5;
const VISIBLE: usize = 6;

/// Общие переменные расчёта: следующая группа их перезаписывает.
const LENGTH: &str = "rf_l"; // длина содержимого вместе с промежутками
const FREE: &str = "rf_f"; // свободная длина
const SHARE: &str = "rf_k"; // доля в начале ряда и её прирост на единицу `grow`
const CURSOR: &str = "rf_c"; // пройденная длина и пройденные доли
const NEXT: &str = "rf_n"; // они же после текущего элемента
const ALONG: &str = "rf_p"; // доли свободного места у начала и конца элемента
const ACROSS: &str = "rf_u"; // то же поперёк группы
const SPAN: &str = "rf_d"; // разница этих долей
const ROOM: &str = "rf_e"; // свободное место и разница привязок краёв

/// Прямоугольник группы.
fn area(group: usize) -> String {
    format!("rf_a{group}")
}

fn shown(group: usize) -> String {
    format!("rf_v{group}")
}

/// Промежуток, выравнивание вдоль группы и поперёк.
fn options(group: usize) -> String {
    format!("rf_g{group}")
}

/// Содержимое группы: сумма длин, сумма долей, число видимых элементов и
/// наибольший размер поперёк.
fn content(group: usize) -> String {
    format!("rf_s{group}")
}

/// Свойства элемента внутри группы.
fn item_box(group: usize, item: usize) -> String {
    format!("rf_b{group}_{item}")
}

/// Места длины вдоль группы и поперёк неё.
fn axes(flow: Flow) -> (usize, usize) {
    match flow {
        Flow::Row => (2, 3),
        Flow::Column => (3, 2),
    }
}

impl Writer<'_> {
    /// Группа, которая стоит на панели сама по себе.
    pub fn root_group(&mut self, index: usize) {
        self.measure(index);
        let style = &self.design.groups[index].style;
        self.place(&area(index), style);
        self.fit(&area(index), index);
        if !self.visibility(&shown(index), style) {
            self.set(&shown(index), "[1]");
        }
        self.arrange(index);
    }

    /// Первый проход, от вложенных групп к внешним: сколько места нужно.
    fn measure(&mut self, index: usize) {
        let group = &self.design.groups[index];
        let (main, cross) = axes(group.flow);
        let (options, content) = (options(index), content(index));

        self.line(format!("; группа {}", group.id.replace(['\r', '\n'], " ")));
        let table = vec![
            (Property::Gap, 0),
            (Property::Align, 1),
            (Property::CrossAlign, 2),
        ];
        self.vector(&options, &group.style, &table, &Props::new(), false);

        let nested: Vec<_> = group.items.iter().map(|id| self.group_index(id)).collect();
        for nested in nested.iter().flatten() {
            self.measure(*nested);
        }
        self.set(&content, "[0]");
        for (item, id) in group.items.iter().enumerate() {
            let name = item_box(index, item);
            self.item_vector(&name, id);
            if let Some(nested) = nested[item] {
                self.fit(&name, nested);
                // Группа, в которой всё скрыто, скрывается сама.
                self.set(&name, format!("{}{{2}}==0 [0] .", self::content(nested)));
            }
            let visible = format!("{name}{{{VISIBLE}}}!=0");
            self.set(
                &content,
                format!("{visible} + {content} [{name}{{{main}}} {name}{{{GROW}}} 1] ."),
            );
            self.set(
                &content,
                format!(
                    "{visible} {name}{{{cross}}}>{content}{{3}} \
                     [{content} {content} {content} {name}{{{cross}}}] . ."
                ),
            );
        }
    }

    /// Незаданный размер группы берётся по её содержимому.
    fn fit(&mut self, target: &str, index: usize) {
        let group = &self.design.groups[index];
        let given = |side: Property| {
            let mut rules = group.style.rules.iter();
            group.style.props.contains_key(&side) || rules.any(|rule| rule.set.contains_key(&side))
        };
        let (content, options) = (content(index), options(index));
        let (main, _) = axes(group.flow);
        let sides = [(Property::Width, 2), (Property::Height, 3)].map(|(side, slot)| {
            if given(side) {
                "0".to_owned()
            } else if slot == main {
                format!("{LENGTH}{{0}}")
            } else {
                format!("{content}{{3}}")
            }
        });
        if sides.iter().all(|side| side == "0") {
            return;
        }
        // Промежутков на один меньше, чем видимых элементов.
        self.set(
            LENGTH,
            format!("- + [{content}{{0}}] * [{content}{{2}}] [{options}{{0}}] [{options}{{0}}]"),
        );
        self.set(
            target,
            format!("+ {target} [0 0 {} {}]", sides[0], sides[1]),
        );
    }

    /// Второй проход, от внешних групп к вложенным: место группы уже известно.
    fn arrange(&mut self, index: usize) {
        let group = &self.design.groups[index];
        let (main, cross) = axes(group.flow);
        let (area, options, content) = (area(index), options(index), content(index));
        self.set(
            FREE,
            format!(
                "- + [{area}{{{main}}}] [{options}{{0}}] \
                 + [{content}{{0}}] * [{content}{{2}}] [{options}{{0}}]"
            ),
        );
        // Если растущих элементов нет, свободное место уходит на выравнивание.
        self.set(
            SHARE,
            format!("{content}{{1}}>0 / [0 1] [1 {content}{{1}}] [{options}{{1}}]"),
        );
        self.set(CURSOR, "[0]");
        for (item, id) in group.items.iter().enumerate() {
            self.item(index, item, id, main, cross);
        }
        // Общие переменные уже свободны: можно раскладывать вложенные группы.
        for id in &group.items {
            if let Some(nested) = self.group_index(id) {
                self.arrange(nested);
            }
        }
    }

    fn group_index(&self, id: &str) -> Option<usize> {
        self.design.groups.iter().position(|known| known.id == id)
    }

    fn item(&mut self, group: usize, item: usize, id: &str, main: usize, cross: usize) {
        let (area, name, options) = (area(group), item_box(group, item), options(group));
        let nested = self.group_index(id);
        let target = match nested {
            Some(nested) => self::area(nested),
            None => self.name(id),
        };

        self.set(
            NEXT,
            format!("+ {CURSOR} [{name}{{{main}}} {name}{{{GROW}}}]"),
        );
        self.set(
            ALONG,
            format!(
                "+ [{SHARE}{{0}} {SHARE}{{0}}] * [{SHARE}{{1}} {SHARE}{{1}}] [{CURSOR}{{1}} {NEXT}{{1}}]"
            ),
        );
        self.set(
            ACROSS,
            format!("{name}{{{STRETCH}}}!=0 [0 1] [{options}{{2}} {options}{{2}}]"),
        );
        self.set(
            SPAN,
            format!("- [{ALONG}{{1}} {ACROSS}{{1}}] [{ALONG}{{0}} {ACROSS}{{0}}]"),
        );

        // Дальше места идут парами «по горизонтали, по вертикали».
        let along_is_x = main == 2;
        let pair = |along: &str, across: &str| {
            if along_is_x {
                format!("{along} {across}")
            } else {
                format!("{across} {along}")
            }
        };
        let free = pair(&format!("{FREE}{{0}}"), &format!("{area}{{{cross}}}"));
        let taken = pair("0", &format!("{name}{{{cross}}}"));
        self.set(
            ROOM,
            format!(
                "- [{free} {free} {area}{{6}} {area}{{7}} {area}{{6}} {area}{{7}}] \
                 [{taken} {taken} {area}{{4}} {area}{{5}} {area}{{4}} {area}{{5}}]"
            ),
        );
        let start = pair(&format!("{ALONG}{{0}}"), &format!("{ACROSS}{{0}}"));
        let end = pair(&format!("{ALONG}{{1}}"), &format!("{ACROSS}{{1}}"));
        let span = pair(&format!("{SPAN}{{0}}"), &format!("{SPAN}{{1}}"));
        let passed = pair(&format!("{CURSOR}{{0}}"), "0");
        self.set(
            &target,
            format!(
                "+ + + [{area}{{0}} {area}{{1}} {name}{{2}} {name}{{3}} \
                 {area}{{4}} {area}{{5}} {area}{{4}} {area}{{5}}] \
                 [{name}{{0}} {name}{{1}}] [{passed}] * [{start} {span} {start} {end}] {ROOM}"
            ),
        );
        self.set(
            CURSOR,
            format!("{name}{{{VISIBLE}}}!=0 + {NEXT} [{options}{{0}}] ."),
        );

        let visible = format!("{name}{{{VISIBLE}}}");
        match nested {
            // Вложенной группе видимость передаётся переменной.
            Some(nested) => {
                let inner = shown(nested);
                self.set(&inner, format!("{}{{0}}==0 [0] [{visible}]", shown(group)));
            }
            None => {
                self.set(&target, format!("{visible}==0 [0] ."));
                self.set(&target, format!("{}{{0}}==0 [0] .", shown(group)));
            }
        }
    }

    /// Размер, доля и видимость элемента с учётом его правил.
    fn item_vector(&mut self, name: &str, id: &str) {
        let table: Table = vec![
            (Property::X, 0),
            (Property::Y, 1),
            (Property::Width, 2),
            (Property::Height, 3),
            (Property::Grow, GROW),
            (Property::Stretch, STRETCH),
            (Property::Visible, VISIBLE),
        ];
        let visible = Props::from([(Property::Visible, Value::Flag(true))]);
        let design = self.design;
        let elements = design
            .elements
            .iter()
            .map(|known| (&known.id, &known.style));
        let groups = design.groups.iter().map(|known| (&known.id, &known.style));
        let style: Option<&Style> = elements
            .chain(groups)
            .find_map(|(known, style)| (known == id).then_some(style));
        if let Some(style) = style {
            self.vector(name, style, &table, &visible, false);
        }
    }
}
