//! Картинки и шрифты темы в настоящем окне.
//!
//! Кадр, который показывает редактор, сравнивается с точками на снимке REAPER.
//! Берутся только непрозрачные точки рисунка: под остальными видна панель.

use std::collections::BTreeMap;

use art::{Plan, Sprite};
use catalog::{Format, Kind, Panel, Property};
use image::RgbaImage;
use preview::{Board, Piece, State};
use project::{Custom, Element, Paint, Project, Props, Scale, Style, Value};
use theme_io::Color;
use walter::Area;

use crate::lab::{Lab, Outcome};
use crate::panels::{COVER, cover, options, places, prepare, tracks};
use crate::picture::{Picture, Rgb};
use crate::report::Report;

/// На столько REAPER может округлить канал цвета.
const TOLERANCE: u8 = 2;

fn color(panel: usize) -> Rgb {
    [17, 90 + panel as u8 * 20, 40]
}

/// Шаблон, в котором у каждой панели сплошной фон своего цвета, а других своих
/// элементов нет: они закрыли бы края, по которым находится панель.
fn project() -> Project {
    let mut project = Project::starter();
    project.name = "ReaForge Art".into();
    for (number, design) in project.panels.values_mut().enumerate() {
        design.elements.retain(|element| element.custom.is_none());
        let mut cover = cover(design);
        let props = &mut cover.style.props;
        props.insert(Property::Background, solid(color(number)));
        design.elements.push(cover);
    }
    project
}

fn solid([r, g, b]: Rgb) -> Value {
    Value::Paint(Paint::solid(Color::new(r, g, b)))
}

/// Фон на картинках надписей и цвет фона, который тема задала тем же надписям.
/// Картинка сильнее: цвет под ней виден быть не должен.
const PICTURE: Rgb = [40, 60, 190];
const UNDER: Rgb = [150, 90, 20];

/// Тот же шаблон, где у каждой надписи есть и картинка, и цвет фона.
fn labels() -> Project {
    let mut project = project();
    project.name = "ReaForge Labels".into();
    let [r, g, b] = PICTURE;
    let face = Some(Paint::solid(Color::new(r, g, b)));
    for (&panel, design) in &mut project.panels {
        for element in &mut design.elements {
            let known = catalog::element(panel, &element.id);
            let Some(known) = known.filter(|known| is_text(known.kind)) else {
                continue;
            };
            let props = &mut element.style.props;
            props.insert(Property::Background, solid(UNDER));
            element.style.rules.iter_mut().for_each(|rule| {
                rule.set.remove(&Property::Background);
            });
            for image in known.images {
                let picture = picture(face);
                project.art.images.insert(image.name.into(), picture);
            }
        }
    }
    project
}

fn picture(face: Option<Paint>) -> project::Picture {
    project::Picture {
        face,
        ..project::Picture::default()
    }
}

fn is_text(kind: Kind) -> bool {
    matches!(kind, Kind::Text | Kind::StatusText)
}

type Found = Vec<(String, Option<String>)>;

pub fn check(lab: &Lab, report: &mut Report) -> Outcome<()> {
    prepare(lab)?;
    each(
        lab,
        report,
        &project(),
        "art",
        |panel, pieces, area, seen| {
            let mut found = buttons(panel, pieces, area, seen.0, seen.1);
            found.extend(fills(panel, pieces, area, seen.1, |piece| {
                let [r, g, b, alpha] = piece.fill?;
                (alpha == u8::MAX).then_some([r, g, b])
            }));
            found
        },
    )?;
    each(
        lab,
        report,
        &labels(),
        "labels",
        |panel, pieces, area, seen| {
            fills(panel, pieces, area, seen.1, |piece| {
                let known = catalog::element(panel, &piece.id)?;
                let format = known.images.first()?.format(known.kind)?;
                // Выделение REAPER делит на три поля: в углу элемента картинки нет.
                (format == Format::Backdrop && piece.id != "sel").then_some(PICTURE)
            })
        },
    )?;
    fonts(lab, report)
}

/// Ставит тему, снимает её во всех масштабах и сверяет каждую видимую панель.
fn each(
    lab: &Lab,
    report: &mut Report,
    project: &Project,
    name: &str,
    compare: impl Fn(Panel, &[Piece], Area, (&BTreeMap<String, Sprite>, &Picture)) -> Found,
) -> Outcome<()> {
    let plan = Plan::new(project);
    report.warnings(&project.name, &lab.apply(&bundle::theme(project)?)?);
    for scale in Scale::ALL {
        let picture = show(lab, scale, name)?;
        let positions = lab.positions()?;
        let sprites = plan.sprites(scale)?;
        for (number, panel) in Panel::ALL.into_iter().enumerate() {
            let title = format!("{name}: {} {} %", panel.prefix(), scale.percent());
            let Some(all) = picture.find(|pixel| pixel == color(number)) else {
                report.check(&title, Some("панель не найдена на снимке".into()));
                continue;
            };
            let board = Board::new(project, panel, None, scale)
                .map_err(|problems| format!("{problems:?}"))?;
            for (index, (area, flags)) in places(panel, all, &positions).into_iter().enumerate() {
                // Нижний трек может не поместиться в окно.
                if area.bottom > all.bottom {
                    continue;
                }
                let title = format!("{title} №{}", index + 1);
                let best = options(panel, flags).into_iter().map(|flags| {
                    let factor = scale.factor();
                    let (width, height) = (area.right - area.left, area.bottom - area.top);
                    let mut state = State::new(width / factor, height / factor);
                    state.flags = flags.into_iter().collect();
                    let pieces = board.arrange(&state);
                    compare(panel, &pieces, area, (&sprites, &picture))
                });
                let best = best.min_by_key(|results| {
                    let failed = |(_, problem): &&(String, Option<String>)| problem.is_some();
                    results.iter().filter(failed).count()
                });
                for (id, problem) in best.unwrap_or_default() {
                    report.check(&format!("{title} {id}"), problem);
                }
            }
        }
    }
    Ok(())
}

/// Показывает основные макеты в этом масштабе и снимает окно.
pub fn show(lab: &Lab, scale: Scale, name: &str) -> Outcome<Picture> {
    for panel in Panel::ALL {
        lab.set_layout(panel, &scale.layout_name(""))?;
    }
    lab.set_tracks(&tracks(scale))?;
    lab.run("reaper.ThemeLayout_RefreshAll()")?;
    Ok(lab.capture(&format!("{name}-{}", scale.percent()))?.0)
}

/// Элементы, которые целиком видны на панели.
fn whole(pieces: &[Piece], area: Area) -> impl Iterator<Item = &Piece> {
    let size = (area.right - area.left, area.bottom - area.top);
    pieces.iter().filter(move |piece| {
        let place = piece.area;
        place.left >= 0.0 && place.top >= 0.0 && place.right <= size.0 && place.bottom <= size.1
    })
}

/// Кнопки и ручки панели.
fn buttons(
    panel: Panel,
    pieces: &[Piece],
    area: Area,
    sprites: &BTreeMap<String, Sprite>,
    picture: &Picture,
) -> Found {
    let buttons = whole(pieces, area).filter_map(|piece| {
        // На остальных картинках REAPER пишет текст.
        let known = catalog::element(panel, &piece.id)
            .filter(|known| matches!(known.kind, Kind::Button | Kind::Fader))?;
        let place = Area {
            left: area.left + piece.area.left,
            top: area.top + piece.area.top,
            right: area.left + piece.area.right,
            bottom: area.top + piece.area.bottom,
        };
        // Какое состояние включено, REAPER не говорит: подходит любое.
        let images = known.images.iter().filter_map(|image| {
            let format = image.format(known.kind)?;
            let sprite = sprites.get(image.name)?;
            match format {
                Format::Button => Some(vec![sprite.frame(0, width(place), height(place))]),
                Format::Knob if piece.is_knob => Some(
                    (0..sprite.frames())
                        .map(|frame| sprite.frame(frame, width(place), height(place)))
                        .collect(),
                ),
                _ => None,
            }
        });
        let mistakes = images
            .flatten()
            .map(|frame| Mistakes::new(&frame, place, picture, TOLERANCE));
        Some((piece.id.clone(), mistakes.min()?.problem()))
    });
    buttons.collect()
}

/// Фон надписей; `wanted` говорит, какой он у элемента.
fn fills(
    panel: Panel,
    pieces: &[Piece],
    area: Area,
    picture: &Picture,
    wanted: impl Fn(&Piece) -> Option<Rgb>,
) -> Found {
    let fills = whole(pieces, area).filter_map(|piece| {
        catalog::element(panel, &piece.id).filter(|known| is_text(known.kind))?;
        let wanted = wanted(piece)?;
        // Угол надписи: до самих букв он не доходит.
        let (x, y) = (
            area.left + piece.area.left + 1.0,
            area.top + piece.area.top + 1.0,
        );
        let found = picture.pixel(x as u32, y as u32);
        let problem = (found != Some(wanted)).then(|| format!("фон {found:?}, ждём {wanted:?}"));
        Some((format!("{}, фон", piece.id), problem))
    });
    fills.collect()
}

fn width(area: Area) -> u32 {
    (area.right - area.left) as u32
}

fn height(area: Area) -> u32 {
    (area.bottom - area.top) as u32
}

/// Непрозрачные точки рисунка, которые на снимке другие.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Mistakes {
    count: usize,
    /// Где первая из них и что там видно.
    first: String,
}

impl Mistakes {
    pub fn new(frame: &RgbaImage, place: Area, picture: &Picture, tolerance: u8) -> Self {
        let mut mistakes = Self::default();
        for (x, y, pixel) in frame.enumerate_pixels() {
            let [r, g, b, alpha] = pixel.0;
            if alpha < u8::MAX {
                continue;
            }
            let found = picture.pixel(place.left as u32 + x, place.top as u32 + y);
            let is_same = found.is_some_and(|found| {
                let mut pairs = found.iter().zip([r, g, b]);
                pairs.all(|(a, b)| a.abs_diff(b) <= tolerance)
            });
            if is_same {
                continue;
            }
            if mistakes.count == 0 {
                mistakes.first = format!("{x}:{y} — {found:?}, ждём {:?}", [r, g, b]);
            }
            mistakes.count += 1;
        }
        mistakes
    }

    pub fn problem(self) -> Option<String> {
        let Self { count, first } = self;
        (count > 0).then(|| format!("не совпало точек: {count}, первая {first}"))
    }
}

/// Размеры букв, при которых соседние шрифты не спутать.
const FONT_SIZES: [u16; 3] = [10, 18, 30];
/// Сторона поля с буквой при 100 %.
const LETTER_SIDE: f32 = 44.0;
/// Высота прописной буквы Segoe UI относительно размера шрифта.
const CAP_HEIGHT: f32 = 0.7;
/// Буква сглажена, поэтому её край известен с точностью до точек.
const FONT_TOLERANCE: f32 = 2.0;
/// Хотя бы один канал белой буквы на чёрном поле светлее этого: сглаживание
/// окрашивает края тонких штрихов.
const INK: u8 = 100;

/// Три надписи разного размера: номер шрифта в раскладке и ключ в файле цветов
/// REAPER считает по-разному.
fn fonts(lab: &Lab, report: &mut Report) -> Outcome<()> {
    let mut project = project();
    project.name = "ReaForge Fonts".into();
    for (font, size) in project.fonts.iter_mut().zip(FONT_SIZES) {
        font.size = size;
        font.weight = 400;
    }
    let design = project.panels.get_mut(&Panel::Track);
    let design = design.ok_or("в шаблоне нет панели трека")?;
    design.groups.clear();
    design.elements.retain(|element| element.id == COVER);
    for index in 0..FONT_SIZES.len() {
        let number = |value: f32| Value::Number(value);
        let props = Props::from([
            (Property::X, number(index as f32 * LETTER_SIDE)),
            (Property::Width, number(LETTER_SIDE)),
            (Property::Height, number(LETTER_SIDE)),
            (Property::Font, number(index as f32 + 1.0)),
            (Property::Color, solid([255, 255, 255])),
            (Property::Background, solid([0, 0, 0])),
        ]);
        let letter = Element {
            id: format!("custom.letter{index}"),
            custom: Some(Custom {
                text: "H".into(),
                ..Custom::default()
            }),
            style: Style {
                props,
                rules: Vec::new(),
            },
        };
        // Первым в списке стоит верхний слой.
        design.elements.insert(0, letter);
    }
    report.warnings("шрифты", &lab.apply(&bundle::theme(&project)?)?);
    let panel = Panel::ALL.iter().position(|panel| *panel == Panel::Track);
    for scale in Scale::ALL {
        let picture = show(lab, scale, "fonts")?;
        let track = picture.find(|pixel| panel.is_some_and(|number| pixel == color(number)));
        let track = track.ok_or("панель трека не найдена на снимке")?;
        let side = LETTER_SIDE * scale.factor();
        for (index, size) in FONT_SIZES.into_iter().enumerate() {
            let left = track.left + index as f32 * side;
            let field = Area {
                left,
                top: track.top,
                right: left + side,
                bottom: track.top + side,
            };
            let ink = picture.find_inside(Some(field), |pixel| pixel.iter().any(|c| *c > INK));
            let found = ink.map_or(0.0, |ink| ink.bottom - ink.top);
            let expected = f32::from(size) * scale.factor() * CAP_HEIGHT;
            let problem = ((found - expected).abs() > FONT_TOLERANCE)
                .then(|| format!("высота буквы {found}, ждём {expected}"));
            let title = format!("шрифт {} при {} %", index + 1, scale.percent());
            report.check(&title, problem);
        }
    }
    Ok(())
}
