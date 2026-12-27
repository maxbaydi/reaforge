//! Заливка фейдера: от начала хода до движка тянется полоса.
//!
//! REAPER рисует только движок, поэтому заливка — его длинный выступ в сторону
//! начала хода. Готовые файлы читаются так же, как их читает REAPER.

use std::collections::BTreeMap;

use art::{FILL_REACH, Plan};
use image::RgbaImage;
use project::{Drawing, FaderSkin, File, Paint, Picture, Project, Role, Scale, Shape, Skin};
use theme_io::{Margins, Sliced};

const LOOK: &str = "Полоса";
const ACROSS: &str = "tcp_volthumb";
const UPRIGHT: &str = "tcp_volthumb_vert";
const STRIP_UPRIGHT: &str = "mcp_volthumb";
const STRIP_ACROSS: &str = "mcp_volthumb_horz";
const SQUARE: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 8"><rect width="8" height="8" fill="#fff"/></svg>"##;

fn bar(filled: bool) -> FaderSkin {
    FaderSkin {
        filled,
        fill: Paint::role(Role::Accent),
        thumb: Paint::role(Role::TextBright),
        thumb_size: 1.0,
        thumb_aspect: 0.5,
        radius: 0.0,
        shadow: 0.0,
        ..FaderSkin::default()
    }
}

fn project(skin: FaderSkin) -> Project {
    let mut project = Project::starter();
    let shape = Shape::Fader(skin);
    project.art.skins.push(Skin {
        id: LOOK.into(),
        shape,
    });
    for image in [ACROSS, UPRIGHT, STRIP_UPRIGHT, STRIP_ACROSS] {
        let picture = Picture {
            skin: Some(LOOK.into()),
            ..Picture::default()
        };
        project.art.images.insert(image.into(), picture);
    }
    project
}

fn project_with_groove(skin: FaderSkin) -> Project {
    let mut project = project(skin);
    let picture = Picture {
        skin: Some(LOOK.into()),
        ..Picture::default()
    };
    project.art.images.insert("tcp_volbg".into(), picture);
    project
}

fn files(project: &Project) -> BTreeMap<String, RgbaImage> {
    let files = Plan::new(project).files().expect("картинки рисуются");
    let decode = |bytes: Vec<u8>| image::load_from_memory(&bytes).unwrap().into_rgba8();
    files
        .into_iter()
        .map(|(path, png)| (path, decode(png)))
        .collect()
}

fn thumb(files: &BTreeMap<String, RgbaImage>, path: &str) -> Sliced {
    let image = files.get(path).unwrap_or_else(|| panic!("нет {path}"));
    Sliced::new(image.clone())
}

fn accent(project: &Project) -> [u8; 4] {
    project
        .palette
        .rgba(Paint::role(Role::Accent))
        .expect("цвет палитры")
}

#[test]
fn a_filled_thumb_trails_a_bar_towards_the_start() {
    let project = project(bar(true));
    let files = files(&project);
    let thumb = thumb(&files, "tcp_volthumb.png");
    let Margins { left, right, .. } = thumb.margins;
    // Полосы хватает на самую широкую панель, а справа выступ — два пустых
    // пикселя: по метке с одной стороны REAPER выступы не узнаёт.
    assert_eq!((left, right), (FILL_REACH, 2));
    let (width, height) = thumb.image.dimensions();
    assert!(width > left + right, "у движка осталось тело: {width}");
    let middle = height / 2;
    for x in [0, left / 2, left - 1] {
        assert_eq!(
            thumb.image.get_pixel(x, middle).0,
            accent(&project),
            "x = {x}"
        );
    }
    assert_eq!(
        thumb.image.get_pixel(width - 1, middle)[3],
        0,
        "пустой выступ справа"
    );
    // Сам движок остаётся своего цвета.
    let body = thumb.image.get_pixel(left + 1, middle).0;
    assert_eq!(
        body,
        project.palette.rgba(Paint::role(Role::TextBright)).unwrap()
    );
}

#[test]
fn the_bar_is_as_thick_as_the_thumb() {
    let lit_rows = |size: f32| {
        let mut skin = bar(true);
        skin.thumb_size = size;
        let thumb = thumb(&files(&project(skin)), "tcp_volthumb.png");
        let lit = |y: &u32| thumb.image.get_pixel(10, *y)[3] > 0;
        let rows = (0..thumb.image.height()).filter(lit).count() as u32;
        // Без тени у картинки движка нет полей: полоса занимает её целиком.
        assert_eq!(rows, thumb.image.height(), "ширина движка {size}");
        rows
    };
    assert_eq!(lit_rows(0.5), lit_rows(1.0).div_ceil(2));
}

#[test]
fn the_groove_of_a_filled_fader_starts_at_its_edge() {
    let start = |filled: bool| {
        let groove = thumb(&files(&project_with_groove(bar(filled))), "tcp_volbg.png");
        let middle = groove.image.height() / 2;
        groove.image.get_pixel(0, middle)[3]
    };
    // Обычный жёлоб отступает от края; под заливкой он начинается там же,
    // где она.
    assert_eq!(start(false), 0);
    assert_eq!(start(true), 255);
}

#[test]
fn only_the_safe_direction_gets_a_bar() {
    let files = files(&project(bar(true)));
    // У треков справа и слева окно кончается, а сверху и снизу — соседние треки:
    // вертикальный фейдер трека остаётся без заливки. В микшере наоборот.
    let upright = thumb(&files, "tcp_volthumb_vert.png").margins;
    assert_eq!((upright.top, upright.bottom), (0, 0));
    let across = thumb(&files, "mcp_volthumb_horz.png").margins;
    assert_eq!((across.left, across.right), (0, 0));
    let strip = thumb(&files, "mcp_volthumb.png");
    assert_eq!((strip.margins.top, strip.margins.bottom), (2, FILL_REACH));
    let (width, height) = strip.image.dimensions();
    assert_eq!(
        strip.image.get_pixel(width / 2, height - 1)[3],
        255,
        "полоса до низа"
    );
    assert_eq!(
        strip.image.get_pixel(width / 2, 0)[3],
        0,
        "пустой выступ сверху"
    );
}

#[test]
fn the_bar_grows_with_the_scale() {
    let files = files(&project(bar(true)));
    for scale in [Scale::Large, Scale::Double] {
        let path = format!("{}/tcp_volthumb.png", scale.percent());
        let reach = (FILL_REACH as f32 * scale.factor()).round() as u32;
        assert_eq!(thumb(&files, &path).margins.left, reach, "{path}");
    }
}

#[test]
fn without_the_setting_nothing_changes() {
    let files = files(&project(bar(false)));
    let margins = thumb(&files, "tcp_volthumb.png").margins;
    assert_eq!(margins, Margins::default());
}

#[test]
fn a_shadow_stays_on_both_sides_of_a_filled_thumb() {
    let mut skin = bar(true);
    skin.shadow = 2.0;
    let margins = thumb(&files(&project(skin)), "tcp_volthumb.png").margins;
    assert!(margins.right > 2, "тень справа: {}", margins.right);
    assert_eq!(margins.left, FILL_REACH + margins.right);
}

/// Проект, где движки нарисованы своим рисунком — белым квадратом.
fn with_own_thumbs(skin: FaderSkin) -> Project {
    let mut project = project(skin);
    project
        .art
        .files
        .insert("square.svg".into(), File::new(SQUARE.to_vec()));
    for image in [ACROSS, STRIP_UPRIGHT] {
        let picture = project.art.images.get_mut(image).unwrap();
        picture.file = Some(Drawing {
            normal: "square.svg".to_owned(),
            ..Drawing::default()
        });
    }
    project
}

#[test]
fn an_own_drawing_keeps_its_look_and_gets_the_bar() {
    const WHITE: [u8; 4] = [255; 4];
    let project = with_own_thumbs(bar(true));
    assert!(project.art.is_filled(ACROSS));
    let files = files(&project);
    let across = thumb(&files, "tcp_volthumb.png");
    let Margins { left, right, .. } = across.margins;
    assert_eq!((left, right), (FILL_REACH, 2));
    let middle = across.image.height() / 2;
    assert_eq!(across.image.get_pixel(0, middle).0, accent(&project));
    // Тело движка — сам рисунок: заливка под ним не видна.
    let body = across.image.width() - left - right;
    for x in [left, left + body / 2, left + body - 1] {
        assert_eq!(across.image.get_pixel(x, middle).0, WHITE, "x = {x}");
    }
    // В полосе микшера заливка идёт вниз.
    let upright = thumb(&files, "mcp_volthumb.png");
    let Margins { top, bottom, .. } = upright.margins;
    assert_eq!((top, bottom), (2, FILL_REACH));
    let (center, last) = (upright.image.width() / 2, upright.image.height() - 1);
    assert_eq!(upright.image.get_pixel(center, last).0, accent(&project));
    assert_eq!(upright.image.get_pixel(center, top).0, WHITE);
}

#[test]
fn an_own_drawing_stays_as_it_is_without_the_setting() {
    let margins = thumb(&files(&with_own_thumbs(bar(false))), "tcp_volthumb.png").margins;
    assert_eq!((margins.left, margins.right), (0, 0));
}

#[test]
fn the_bar_can_be_narrower_than_the_thumb() {
    // Сколько строк занимает заливка и с какой строки начинается.
    let rows = |fill_width: f32, thumb_size: f32| {
        let skin = FaderSkin {
            fill_width,
            thumb_size,
            ..bar(true)
        };
        let thumb = thumb(&files(&project(skin)), "tcp_volthumb.png");
        let height = thumb.image.height();
        let lit: Vec<u32> = (0..height)
            .filter(|y| thumb.image.get_pixel(10, *y)[3] > 0)
            .collect();
        (lit.len() as u32, lit[0], height)
    };
    let (whole, _, height) = rows(0.0, 1.0);
    assert_eq!(whole, height, "без настройки — во весь движок");
    // Половина ширины фейдера, посередине движка.
    let (half, first, _) = rows(0.5, 1.0);
    assert_eq!((half, first), (height / 2, height / 4));
    // Шире движка заливка не бывает.
    let (wide, _, small) = rows(1.0, 0.5);
    assert_eq!(wide, small);
}

#[test]
fn the_project_tells_which_thumbs_are_filled() {
    let project = project(bar(true));
    assert!(project.art.is_filled(ACROSS));
    assert!(!project.art.is_filled("tcp_panthumb"), "картинка без вида");
    assert!(!self::project(bar(false)).art.is_filled(ACROSS));
}

#[test]
fn the_setting_is_kept_in_the_file() {
    let project = project(bar(true));
    let read = Project::from_json(&project.to_json()).expect("проект читается");
    assert_eq!(read.art.skin::<FaderSkin>(Some(LOOK)), bar(true));
    let narrow = FaderSkin {
        fill_width: 0.4,
        ..bar(true)
    };
    let kept = self::project(narrow.clone());
    let read = Project::from_json(&kept.to_json()).expect("проект читается");
    assert_eq!(read.art.skin::<FaderSkin>(Some(LOOK)), narrow);
    assert!(kept.to_json().contains("fill-width"));
    // Старые проекты читаются без заливки.
    assert!(!FaderSkin::default().filled);
    assert_eq!(FaderSkin::default().fill_width, 0.0);
}
