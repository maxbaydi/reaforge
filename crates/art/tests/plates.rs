//! Пластины: фон панели, полей и имён.

use std::collections::BTreeMap;

use art::{Plan, Sprite};
use catalog::{Format, Panel, Property};
use image::{Rgba, RgbaImage};
use project::{
    MeterSkin, Paint, Picture, PlateSkin, Project, Role, Scale, Shape, Skin, Value, suits,
};
use theme_io::Color;

const PINK: Rgba<u8> = Rgba([255, 0, 255, 255]);

/// Пустая тема с одной пластиной и элементами транспорта.
fn project(plate: PlateSkin) -> Project {
    let mut project = Project::starter();
    project.art.images.clear();
    project.art.skins.push(Skin {
        id: "Экран".into(),
        shape: Shape::Plate(plate),
    });
    project
}

fn flat() -> PlateSkin {
    PlateSkin {
        relief: 0.0,
        border_width: 0.0,
        ..PlateSkin::default()
    }
}

fn wear(project: &mut Project, image: &str) {
    let picture = Picture {
        skin: Some("Экран".into()),
        ..Picture::default()
    };
    project.art.images.insert(image.into(), picture);
}

fn sprites(project: &Project, scale: Scale) -> BTreeMap<String, Sprite> {
    assert_eq!(project.problems(), []);
    Plan::new(project)
        .sprites(scale)
        .expect("картинки рисуются")
}

fn files(project: &Project) -> BTreeMap<String, RgbaImage> {
    let files = Plan::new(project).files().expect("картинки рисуются");
    let decode = |bytes: Vec<u8>| image::load_from_memory(&bytes).unwrap().into_rgba8();
    files
        .into_iter()
        .map(|(path, png)| (path, decode(png)))
        .collect()
}

fn color(project: &Project, role: Role) -> Rgba<u8> {
    Rgba(project.palette.rgba(Paint::role(role)).unwrap())
}

fn brightness(pixel: &Rgba<u8>) -> u32 {
    pixel.0[..3].iter().map(|channel| u32::from(*channel)).sum()
}

#[test]
fn corners_stay_round_at_any_size_and_scale() {
    let mut project = project(PlateSkin {
        radius: 8.0,
        ..flat()
    });
    wear(&mut project, "tcp_namebg");
    let panel = color(&project, Role::Panel);
    for scale in Scale::ALL {
        let sprite = &sprites(&project, scale)["tcp_namebg"];
        assert_eq!(sprite.format, Format::Backdrop);
        let radius = (8.0 * scale.factor()) as u32;
        for (width, height) in [(320, 72), (600, 40)] {
            let factor = scale.factor();
            let size = |side: u32| (side as f32 * factor) as u32;
            let (width, height) = (size(width), size(height));
            let image = sprite.frame(0, width, height);
            for (x, y) in [
                (0, 0),
                (width - 1, 0),
                (0, height - 1),
                (width - 1, height - 1),
            ] {
                assert_eq!(image.get_pixel(x, y)[3], 0, "угол {x}:{y} при {scale:?}");
            }
            for (x, y) in [(radius, 0), (0, radius), (width / 2, height / 2)] {
                assert_eq!(*image.get_pixel(x, y), panel, "{x}:{y} при {scale:?}");
            }
        }
    }
}

#[test]
fn relief_runs_down_and_a_sunken_plate_is_darker_at_the_top() {
    let column = |sunken: bool| {
        let mut project = project(PlateSkin {
            relief: 0.6,
            sunken,
            ..flat()
        });
        wear(&mut project, "tcp_bg");
        let image = sprites(&project, Scale::Normal)["tcp_bg"].frame(0, 320, 72);
        [3, 36, 68].map(|y| brightness(image.get_pixel(160, y)))
    };
    let [top, middle, bottom] = column(false);
    assert!(top > middle && middle > bottom, "{top} {middle} {bottom}");
    let [top, middle, bottom] = column(true);
    assert!(top < middle && middle <= bottom, "{top} {middle} {bottom}");
}

#[test]
fn plates_are_put_on_only_where_they_were_chosen() {
    let mut project = project(flat());
    let names = |project: &Project| {
        let files = files(project).into_keys();
        let is_frame = |path: &String| path.contains("tcp_") && path.contains("bg");
        files.filter(is_frame).collect::<Vec<_>>()
    };
    let before = names(&project);
    assert!(
        !before.iter().any(|path| path == "tcp_bg.png"),
        "{before:?}"
    );
    // В плане фоны есть всегда: окно показывает, что им можно дать вид.
    let plan = Plan::for_panel(&project, Panel::Track);
    let frame: Vec<&str> = plan
        .slots()
        .iter()
        .filter(|slot| slot.element.is_empty())
        .map(|slot| slot.image.as_str())
        .collect();
    assert_eq!(
        frame,
        ["tcp_bg", "tcp_bgsel", "tcp_folderbg", "tcp_folderbgsel"]
    );

    // Если задан один фон панели, нужны все: иначе в других состояниях REAPER
    // нарисует встроенный.
    wear(&mut project, "tcp_bg");
    let after = names(&project);
    for name in ["tcp_bg", "tcp_bgsel", "tcp_folderbg", "tcp_folderbgsel"] {
        for folder in ["", "150/", "200/"] {
            let path = format!("{folder}{name}.png");
            assert!(after.contains(&path), "нет {path}");
        }
    }
    let sprites = sprites(&project, Scale::Normal);
    let center = |name: &str| *sprites[name].frame(0, 320, 72).get_pixel(160, 36);
    assert_eq!(center("tcp_folderbg"), color(&project, Role::Panel));
    let selected = color(&project, Role::Selected);
    assert_eq!(center("tcp_bgsel"), selected);
    assert_eq!(center("tcp_folderbgsel"), selected);
}

#[test]
fn panel_background_is_opaque() {
    // Под прозрачными углами REAPER оставил бы белый цвет.
    let mut project = project(PlateSkin {
        radius: 6.0,
        ..flat()
    });
    wear(&mut project, "mcp_bg");
    let image = sprites(&project, Scale::Normal)["mcp_bg"].frame(0, 84, 400);
    assert!(image.pixels().all(|pixel| pixel[3] == 255));
    assert_eq!(*image.get_pixel(0, 0), color(&project, Role::Ground));
    assert_eq!(*image.get_pixel(42, 200), color(&project, Role::Panel));
}

#[test]
fn folder_indent_has_its_own_color() {
    // Без этих картинок REAPER рисует у вложенных треков синий клин.
    let mut project = Project::starter();
    project.settings.folder_shade = Paint::role(Role::Accent);
    let accent = color(&project, Role::Accent);
    let files = files(&project);
    for name in ["folder_start", "folder_indent", "folder_end"] {
        for folder in ["", "150/", "200/"] {
            let image = &files[&format!("{folder}{name}.png")];
            assert!(image.pixels().all(|pixel| *pixel == accent), "{name}");
        }
    }
    project.settings.folder_shade = Paint::Track { alpha: 255 };
    assert_eq!(
        project.problems().len(),
        1,
        "цвет трека картинке неизвестен"
    );
}

#[test]
fn own_color_and_track_name_background() {
    let mut project = project(flat());
    wear(&mut project, "tcp_namebg");
    let picture = project.art.images.get_mut("tcp_namebg").unwrap();
    let green = Color::new(10, 200, 30);
    picture.face = Some(Paint::solid(green));
    let image = sprites(&project, Scale::Normal)["tcp_namebg"].frame(0, 80, 20);
    assert_eq!(*image.get_pixel(40, 10), Rgba([10, 200, 30, 255]));
}

#[test]
fn transport_field_is_opaque_and_its_corners_take_the_background() {
    let mut project = project(PlateSkin {
        radius: 6.0,
        face: Paint::role(Role::Field),
        ..flat()
    });
    let files_before = files(&project);
    assert!(!files_before.contains_key("transport_status_bg.png"));
    wear(&mut project, "transport_status_bg");
    let design = project.panels.get_mut(&Panel::Transport).unwrap();
    let mut elements = design.elements.iter_mut();
    let status = elements.find(|element| element.id == "status").unwrap();
    let around = Value::Paint(Paint::role(Role::PanelRaised));
    status.style.props.insert(Property::Background, around);
    let image = sprites(&project, Scale::Normal)["transport_status_bg"].frame(0, 220, 32);
    assert!(image.pixels().all(|pixel| pixel[3] == 255));
    assert_eq!(*image.get_pixel(0, 0), color(&project, Role::PanelRaised));
    assert_eq!(*image.get_pixel(110, 16), color(&project, Role::Field));
}

#[test]
fn edges_are_marked_for_reaper() {
    let mut project = project(PlateSkin {
        radius: 5.0,
        ..flat()
    });
    wear(&mut project, "tcp_bg");
    let files = files(&project);
    let image = &files["tcp_bg.png"];
    let along = |line: Vec<&Rgba<u8>>| line.into_iter().filter(|pixel| **pixel == PINK).count();
    let first_row = (0..image.width()).map(|x| image.get_pixel(x, 0)).collect();
    assert!(along(first_row) > 5, "левый край не помечен");
    let last = image.width() - 1;
    let last_column = (0..image.height())
        .map(|y| image.get_pixel(last, y))
        .collect();
    assert!(along(last_column) > 5, "нижний край не помечен");
}

#[test]
fn meter_background_belongs_to_the_meter_look() {
    let plate = Shape::Plate(PlateSkin::default());
    let meter = Shape::Meter(MeterSkin::default());
    assert!(suits(&plate, Format::Backdrop) && !suits(&meter, Format::Backdrop));
    assert!(suits(&meter, Format::Well) && !suits(&plate, Format::Well));
    let project = project(flat());
    let plan = Plan::for_panel(&project, Panel::Track);
    let mut wells = plan
        .slots()
        .iter()
        .filter(|slot| slot.format == Format::Well);
    assert!(wells.all(|slot| slot.element == "meter"));
}

#[test]
fn mixer_sections_are_opaque_and_match_the_panel() {
    // Прозрачный фон секций эффектов и посылов REAPER показывает белым.
    let mut project = project(flat());
    let center = |project: &Project, name: &str| {
        let image = sprites(project, Scale::Normal)[name].frame(0, 76, 100);
        assert!(image.pixels().all(|pixel| pixel[3] == 255), "{name}");
        *image.get_pixel(38, 50)
    };
    let panel = color(&project, Role::Panel);
    let selected = color(&project, Role::Selected);
    assert_eq!(center(&project, "mcp_extmixbg"), panel);
    assert_eq!(center(&project, "mcp_extmixbgsel"), selected);
    assert_eq!(center(&project, "mcp_mainextmixbg"), panel);

    wear(&mut project, "mcp_mainbg");
    let raised = Paint::role(Role::PanelRaised);
    project.art.images.get_mut("mcp_mainbg").unwrap().face = Some(raised);
    let own = color(&project, Role::PanelRaised);
    assert_eq!(center(&project, "mcp_mainextmixbg"), own);
    assert_eq!(center(&project, "mcp_mainextmixbgsel"), selected);
}
