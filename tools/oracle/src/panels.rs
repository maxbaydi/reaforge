//! Собранная тема целиком: все панели, макеты, масштабы и состояния.
//!
//! Каждый элемент стартового шаблона заменяется прямоугольником своего цвета с
//! теми же координатами, правилами и группой. Из расчёта рисуется ожидаемая
//! панель со всеми слоями и сравнивается со снимком точка в точку.

use bridge::ThemeFiles;
use catalog::{Flag, Kind, Operator, Panel, Property};
use compiler::Compiler;
use project::{Custom, Design, Element, Paint, Project, Props, Scale, Style, Value};
use theme_io::Color;
use walter::{Area, Env, Program, place};

use crate::lab::{Lab, Outcome, Position, TRACKS, Track, visible};
use crate::picture::{Picture, Rgb};
use crate::report::Report;

/// Свойства, которые определяют место. Остальные у проб не нужны.
const PLACEMENT: [Property; 11] = [
    Property::Visible,
    Property::X,
    Property::Y,
    Property::Width,
    Property::Height,
    Property::AnchorLeft,
    Property::AnchorTop,
    Property::AnchorRight,
    Property::AnchorBottom,
    Property::Grow,
    Property::Stretch,
];

const EXTENDED_MIXER: &str = "extmixer.position";

/// Трек внутри папки: REAPER сдвигает его панель вправо.
const NESTED_TRACK: usize = 1;

/// Параметр шаблона, от которого зависит окраска панелей.
const PARAMETER: &str = "track_colors";

/// Высоты треков при 100 %: выше и ниже каждого порога шаблона.
const TRACK_HEIGHTS: [u32; TRACKS] = [90, 26, 50, 74, 36];

/// Состояния, которые проверка даёт трекам: см. [`prepare`].
fn track_flags(index: usize) -> &'static [Flag] {
    match index {
        0 => &[Flag::Folder, Flag::Colored],
        1 => &[Flag::Selected],
        3 => &[Flag::Armed, Flag::WidePan],
        4 => &[Flag::Colored, Flag::Selected],
        _ => &[],
    }
}

#[derive(Clone)]
struct Probe {
    /// Имя элемента, который изображает проба.
    source: String,
    color: Rgb,
}

/// Панель с пробами: первая проба лежит выше всех.
struct Board {
    panel: Panel,
    program: Program,
    probes: Vec<Probe>,
}

/// Цвет пробы. У каждой пары «панель, номер» он свой.
fn color(panel: usize, index: usize) -> Rgb {
    [
        70 + panel as u8 * 25,
        3 + index as u8 * 7,
        203 - index as u8 * 5,
    ]
}

/// Имя пробы вместо имени элемента.
fn probe_id(index: usize) -> String {
    format!("custom.p{index}")
}

fn placement(props: &Props) -> Props {
    let kept = props
        .iter()
        .filter(|(property, _)| PLACEMENT.contains(property));
    kept.map(|(property, value)| (*property, *value)).collect()
}

/// Шаблон, в котором вместо элементов — пробы, и их список по панелям.
fn probe_project() -> (Project, Vec<(Panel, Vec<Probe>)>) {
    let mut project = Project::starter();
    project.name = "ReaForge Panels".into();
    let mut lists = Vec::new();
    for (number, (&panel, design)) in project.panels.iter_mut().enumerate() {
        design.elements.push(cover(design));
        let mut probes = Vec::new();
        let mut elements = Vec::new();
        let placed = design
            .elements
            .iter()
            .filter(|element| catalog::kind(panel, &element.id).is_some_and(Kind::is_placed));
        for (index, element) in placed.enumerate() {
            let [r, g, b] = color(number, index);
            let mut style = Style {
                props: placement(&element.style.props),
                rules: element.style.rules.clone(),
            };
            for rule in &mut style.rules {
                rule.set = placement(&rule.set);
            }
            let fill = Value::Paint(Paint::solid(Color::new(r, g, b)));
            style.props.insert(Property::Background, fill);
            elements.push(Element {
                id: probe_id(index),
                custom: Some(Custom::default()),
                style,
            });
            for item in design.groups.iter_mut().flat_map(|group| &mut group.items) {
                if *item == element.id {
                    *item = probe_id(index);
                }
            }
            probes.push(Probe {
                source: element.id.clone(),
                color: [r, g, b],
            });
        }
        elements.extend(sections(panel));
        design.elements = elements;
        lists.push((panel, probes));
    }
    (project, lists)
}

/// Имя элемента, который закрывает панель целиком.
pub const COVER: &str = "custom.cover";

/// Элемент под всеми остальными: по нему на снимке находится сама панель.
pub fn cover(design: &Design) -> Element {
    let own = &design.style.props;
    let sides = [Property::Width, Property::Height];
    let sides = sides.map(|side| (side, own.get(&side).copied()));
    let sides = sides
        .into_iter()
        .filter_map(|(side, size)| Some((side, size?)));
    let anchors = [Property::AnchorRight, Property::AnchorBottom];
    let anchors = anchors.map(|anchor| (anchor, Value::Number(1.0)));
    Element {
        id: COVER.into(),
        custom: Some(Custom::default()),
        style: Style {
            props: sides.chain(anchors).collect(),
            rules: Vec::new(),
        },
    }
}

/// Секции микшера в углу панели. Пока их место не задано, REAPER отводит под них
/// её верх.
pub fn sections(panel: Panel) -> Option<Element> {
    catalog::element(panel, EXTENDED_MIXER)?;
    let corner = [Property::Width, Property::Height].map(|side| (side, Value::Number(1.0)));
    Some(Element {
        id: EXTENDED_MIXER.into(),
        custom: None,
        style: Style {
            props: Props::from(corner),
            rules: Vec::new(),
        },
    })
}

/// Вид панели на одном шаге: макет проекта и масштаб.
type Look = (Option<String>, Scale);

fn looks(project: &Project, panel: Panel) -> Vec<Look> {
    let named = project.panels[&panel].layouts.iter().cloned().map(Some);
    let layouts: Vec<Option<String>> = std::iter::once(None).chain(named).collect();
    let all = Scale::ALL.into_iter();
    all.flat_map(|scale| layouts.iter().map(move |layout| (layout.clone(), scale)))
        .collect()
}

pub fn check(lab: &Lab, report: &mut Report) -> Outcome<()> {
    let (project, lists) = probe_project();
    let compiler = Compiler::new(&project).map_err(|problems| format!("{problems:?}"))?;
    let theme = compiler.theme();
    let mut files = ThemeFiles::new(&project.name, theme.colors);
    files.add("rtconfig.txt", theme.layout);
    prepare(lab)?;
    report.warnings("шаблон из проб", &lab.apply(&files)?);

    let steps = Panel::ALL.map(|panel| looks(&project, panel).len());
    let steps = steps.into_iter().max().unwrap_or(0);
    // Последний шаг повторяет первый с другим значением параметра темы.
    for step in 0..=steps {
        let parameter = i32::from(step < steps);
        lab.run(&format!(
            "reaper.ThemeLayout_SetParameter(0, {parameter}, false)"
        ))?;
        let mut shown = Vec::new();
        for (panel, probes) in &lists {
            let looks = looks(&project, *panel);
            let (layout, scale) = looks[step % steps % looks.len()].clone();
            let name = scale.layout_name(layout.as_deref().unwrap_or_default());
            lab.set_layout(*panel, &name)?;
            let source = compiler.panel(*panel, layout.as_deref(), scale);
            let board = Board {
                panel: *panel,
                program: Program::parse(&source),
                probes: probes.clone(),
            };
            shown.push((board, name, scale));
        }
        let (_, _, scale) = &shown[0];
        lab.set_tracks(&tracks(*scale))?;
        lab.run("reaper.ThemeLayout_RefreshAll()")?;
        let (picture, _) = lab.capture(&format!("panels-{step}"))?;
        let positions = lab.positions()?;
        for (board, name, _) in &shown {
            let name = if name.is_empty() {
                "основной"
            } else {
                name
            };
            board.check(name, parameter, &picture, &positions, report);
        }
    }
    Ok(())
}

/// Открывает все панели и даёт трекам постоянные состояния.
pub fn prepare(lab: &Lab) -> Outcome<()> {
    lab.run(&format!(
        "reaper.SetMasterTrackVisibility(1)\n\
         local mixer = 40078\n\
         if reaper.GetToggleCommandState(mixer) == 0 then reaper.Main_OnCommand(mixer, 0) end\n\
         local blue = reaper.ColorToNative(40, 120, 200) | 0x1000000\n\
         local function set(index, name, value)\n\
           reaper.SetMediaTrackInfo_Value(reaper.GetTrack(0, index), name, value)\n\
         end\n\
         set(0, 'I_FOLDERDEPTH', 1) set({NESTED_TRACK}, 'I_FOLDERDEPTH', -1)\n\
         set(0, 'I_CUSTOMCOLOR', blue) set(4, 'I_CUSTOMCOLOR', blue)\n\
         set(3, 'I_PANMODE', 5)"
    ))?;
    Ok(())
}

pub fn tracks(scale: Scale) -> [Track; TRACKS] {
    std::array::from_fn(|index| Track {
        height: (TRACK_HEIGHTS[index] as f32 * scale.factor()) as u32,
        selected: track_flags(index).contains(&Flag::Selected),
        armed: track_flags(index).contains(&Flag::Armed),
    })
}

impl Board {
    fn check(
        &self,
        layout: &str,
        parameter: i32,
        picture: &Picture,
        positions: &[Position],
        report: &mut Report,
    ) {
        let is_ours = |pixel: Rgb| self.probes.iter().any(|probe| probe.color == pixel);
        let title = format!("{} «{layout}»", self.panel.prefix());
        let Some(all) = picture.find(is_ours) else {
            report.check(&title, Some("панель не найдена на снимке".into()));
            return;
        };
        for (index, (area, flags)) in places(self.panel, all, positions).into_iter().enumerate() {
            let size = (area.right - area.left, area.bottom - area.top);
            let title = format!("{title} №{} {}×{}", index + 1, size.0, size.1);
            let options = options(self.panel, flags);
            let problems = options
                .iter()
                .map(|flags| self.differences(flags, parameter, area, picture));
            let best =
                problems.min_by_key(|problem| problem.as_ref().map_or(0, |(count, _)| *count));
            report.check(&title, best.flatten().map(|(_, text)| text));
        }
    }

    /// Число несовпавших точек и элементы, к которым они относятся.
    fn differences(
        &self,
        flags: &[Flag],
        parameter: i32,
        area: Area,
        picture: &Picture,
    ) -> Option<(usize, String)> {
        let size = (area.right - area.left, area.bottom - area.top);
        let expected = self.draw(flags, parameter, size);
        let width = size.0 as usize;
        let name = |color: Option<Rgb>| {
            let probe = self.probes.iter().find(|probe| Some(probe.color) == color);
            probe.map_or("—", |probe| probe.source.as_str())
        };
        let mut count = 0;
        let mut pairs: Vec<(String, u32, u32)> = Vec::new();
        for (index, expected) in expected.iter().enumerate() {
            let (x, y) = ((index % width) as u32, (index / width) as u32);
            let found = picture.pixel(area.left as u32 + x, area.top as u32 + y);
            if found != *expected {
                count += 1;
                let pair = format!("{} вместо {}", name(found), name(*expected));
                if !pairs.iter().any(|(known, ..)| *known == pair) {
                    pairs.push((pair, x, y));
                }
            }
        }
        let shown: Vec<String> = pairs
            .iter()
            .take(6)
            .map(|(pair, x, y)| format!("{pair} в ({x}, {y})"))
            .collect();
        (count > 0).then(|| (count, format!("точек {count}: {}", shown.join("; "))))
    }

    /// Панель, как её должен показать REAPER: первый элемент списка — верхний.
    fn draw(&self, flags: &[Flag], parameter: i32, size: (f32, f32)) -> Vec<Option<Rgb>> {
        let mut env = Env::reaper(size.0, size.1).with(PARAMETER, parameter as f32);
        for test in flags.iter().filter_map(|flag| flag.test(self.panel)) {
            let value = match test.operator {
                Operator::AnyBit => env.get(test.variable).unwrap_or(0.0) + test.enabled(),
                _ => test.enabled(),
            };
            env.set(test.variable, value);
        }
        let output = self.program.evaluate(None, &env);
        let base = output.get(&catalog::name(self.panel, "", "size"));
        let base = base.map_or(size, |base| (base[0], base[1]));
        let (width, height) = (size.0 as usize, size.1 as usize);
        let mut canvas = vec![None; width * height];
        for (index, probe) in self.probes.iter().enumerate().rev() {
            let coords = output.get(&catalog::name(self.panel, &probe_id(index), ""));
            let area = coords.and_then(|coords| visible(place(&coords, base, size), size));
            let Some(area) = area else { continue };
            for y in area.top as usize..area.bottom as usize {
                canvas[y * width + area.left as usize..y * width + area.right as usize]
                    .fill(Some(probe.color));
            }
        }
        canvas
    }
}

/// Панели одного вида на снимке: место и состояние. `all` — прямоугольник,
/// который они занимают вместе. Панель, которую закрыл край окна, пропускается:
/// сверить её целиком нельзя.
pub fn places(panel: Panel, all: Area, positions: &[Position]) -> Vec<(Area, Vec<Flag>)> {
    let Some(first) = positions.first() else {
        return Vec::new();
    };
    let indent = Project::starter().settings.folder_indent as f32;
    let place = |index: usize, position: &Position| match panel {
        Panel::Track => {
            let top = all.top + position.tcp_y - first.tcp_y;
            let nested = if index == NESTED_TRACK { indent } else { 0.0 };
            Some(Area {
                left: all.left + nested,
                top,
                bottom: top + position.tcp_height,
                ..all
            })
        }
        Panel::Mixer => {
            let left = all.left + position.mcp_x - first.mcp_x;
            Some(Area {
                left,
                right: left + position.mcp_width,
                ..all
            })
        }
        _ => None,
    };
    if place(0, first).is_none() {
        return vec![(all, Vec::new())];
    }
    let tracks = positions.iter().enumerate();
    tracks
        .filter_map(|(index, position)| {
            Some((place(index, position)?, track_flags(index).to_vec()))
        })
        .filter(|(area, _)| area.bottom <= all.bottom && area.right <= all.right)
        .collect()
}

/// Состояния, в которых может быть панель. Что показывает транспорт, REAPER
/// решает по своим настройкам и скрипту не сообщает: подходит любое сочетание.
pub fn options(panel: Panel, flags: Vec<Flag>) -> Vec<Vec<Flag>> {
    if panel != Panel::Transport {
        return vec![flags];
    }
    let flags = [Flag::RateShown, Flag::SignatureShown, Flag::Centered];
    (0..1 << flags.len())
        .map(|mask: usize| {
            let chosen = flags.iter().enumerate();
            chosen
                .filter(|(bit, _)| mask & (1 << bit) != 0)
                .map(|(_, flag)| *flag)
                .collect()
        })
        .collect()
}
