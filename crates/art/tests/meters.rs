//! Рисунок поверх индикатора: сегменты, деления и объём каналов.

use art::{Plan, Slot, Sprite};
use catalog::{Axis, Format, METER_RMS_ROW, Panel, Property, level_share};
use image::{Rgba, RgbaImage};
use project::{
    Drawing, Element, File, Flow, Group, MeterSkin, Paint, Picture, Project, Props, Role, Scale,
    Shape, Skin, Style, Value, suits,
};

const OVERLAYS: [&str; 3] = ["meter_ol_mcp", "meter_ol_mcp_master", "meter_ol_tcp"];
const HEIGHT: u32 = 100;

/// Тема, у которой индикатор полосы микшера — 10 × 100, с таким видом.
fn project(skin: MeterSkin) -> Project {
    let mut project = Project::starter();
    let skins = &mut project.art.skins;
    skins.retain(|known| !matches!(known.shape, Shape::Meter(_)));
    skins.push(Skin {
        id: "Индикатор".into(),
        shape: Shape::Meter(skin),
    });
    for panel in [Panel::Mixer, Panel::MasterMixer] {
        let design = project.panels.get_mut(&panel).expect("микшер");
        // Вне группы: в ней индикатор забрал бы свободное место.
        design.groups.clear();
        design.elements.retain(|known| known.id == "meter");
        let sides = [
            (Property::X, 5.0),
            (Property::Y, 5.0),
            (Property::Width, 10.0),
            (Property::Height, HEIGHT as f32),
        ];
        let sides = sides.map(|(side, length)| (side, Value::Number(length)));
        design.elements[0].style.props = sides.into();
    }
    assert_eq!(project.problems(), []);
    project
}

fn slot<'a>(plan: &'a Plan, name: &str) -> &'a Slot {
    let mut slots = plan.slots().iter();
    slots
        .find(|slot| slot.image == name)
        .expect("картинка есть")
}

fn overlay(project: &Project, name: &str, scale: Scale) -> RgbaImage {
    let plan = Plan::new(project);
    let sprite: Sprite = plan.sprite(slot(&plan, name), scale).expect("рисуется");
    sprite.cell(0)
}

/// Строки, на которых накладка что-то рисует, снизу вверх.
fn drawn(image: &RgbaImage) -> Vec<u32> {
    let (width, height) = image.dimensions();
    let is_drawn = |y: &u32| (0..width).all(|x| image.get_pixel(x, *y).0[3] == 255);
    let is_clear = |y: u32| (0..width).all(|x| image.get_pixel(x, y).0[3] == 0);
    let lines: Vec<u32> = (0..height).filter(is_drawn).collect();
    assert!((0..height).all(|y| lines.contains(&y) || is_clear(y)));
    lines.into_iter().map(|y| height - 1 - y).rev().collect()
}

#[test]
fn a_plain_meter_needs_no_overlay() {
    let plan = Plan::new(&project(MeterSkin::default()));
    assert!(OVERLAYS.iter().all(|name| slot(&plan, name).is_spare()));
    let files = plan.files().expect("рисуются");
    assert!(files.iter().all(|(name, _)| !name.contains("meter_ol")));
    // Общий вид индикатора относится и к накладке.
    let meter = Shape::Meter(MeterSkin::default());
    assert!(suits(&meter, Format::Overlay));
    assert_eq!(slot(&plan, "meter_ol_mcp").format, Format::Overlay);
}

#[test]
fn segments_are_even_and_start_at_the_bottom() {
    let skin = MeterSkin {
        segment: 4.0,
        segment_gap: 1.0,
        ..MeterSkin::default()
    };
    let project = project(skin);
    let lines = drawn(&overlay(&project, "meter_ol_mcp", Scale::Normal));
    // Четыре точки сегмента, одна — просвета.
    let expected: Vec<u32> = (0..HEIGHT).filter(|from| from % 5 == 4).collect();
    assert_eq!(lines, expected);
    // На крупном экране сегменты растут вместе с индикатором и остаются ровными.
    let lines = drawn(&overlay(&project, "meter_ol_mcp", Scale::Double));
    let expected: Vec<u32> = (0..HEIGHT * 2).filter(|from| from % 10 >= 8).collect();
    assert_eq!(lines, expected);
}

#[test]
fn a_gap_has_the_background_color() {
    let ground = Paint::role(Role::Accent);
    let skin = MeterSkin {
        segment: 3.0,
        background: ground,
        ..MeterSkin::default()
    };
    let project = project(skin);
    let image = overlay(&project, "meter_ol_mcp", Scale::Normal);
    let color = project.palette.rgba(ground).expect("цвет палитры");
    assert_eq!(*image.get_pixel(0, HEIGHT - 4), Rgba(color));
}

#[test]
fn a_gap_thinner_than_a_pixel_is_faint() {
    let project = project(MeterSkin {
        segment: 3.0,
        segment_gap: 0.5,
        ..MeterSkin::default()
    });
    let alpha = |scale: Scale| {
        let image = overlay(&project, "meter_ol_mcp", scale);
        let from_bottom = 3 * scale.factor() as u32 + 1;
        image.get_pixel(0, image.height() - from_bottom).0[3]
    };
    assert!((120..=135).contains(&alpha(Scale::Normal)));
    // На крупном экране та же линия занимает целый пиксель.
    assert_eq!(alpha(Scale::Double), 255);
}

#[test]
fn ticks_stand_at_their_levels() {
    let ink = Paint::role(Role::Accent);
    let skin = MeterSkin {
        ticks: true,
        tick: ink,
        ..MeterSkin::default()
    };
    let project = project(skin);
    let rows = |name: &str, length: f32| {
        let image = overlay(&project, name, Scale::Normal);
        let color = Rgba(project.palette.rgba(ink).expect("цвет"));
        let mut lines = drawn(&image);
        assert!(
            lines
                .iter()
                .all(|y| *image.get_pixel(0, HEIGHT - 1 - y) == color)
        );
        lines.reverse();
        let shares = lines.iter().map(|y| (HEIGHT - 1 - y) as f32 + 0.5);
        // Индикатор низкий: остаются главные отметки, через 12 дБ.
        let levels = [0.0, -12.0, -24.0, -36.0, -48.0, -60.0];
        assert_eq!(lines.len(), levels.len(), "{name}: {lines:?}");
        for (row, level) in shares.zip(levels) {
            let wanted = level_share(level) * length;
            assert!(
                (row - wanted).abs() <= 1.0,
                "{name} {level}: {row}, а не {wanted}"
            );
        }
    };
    rows("meter_ol_mcp", HEIGHT as f32);
    // Накладка мастера закрывает и строку RMS, а шкалы под ней нет.
    rows("meter_ol_mcp_master", HEIGHT as f32 - METER_RMS_ROW);
}

#[test]
fn a_lying_meter_is_divided_across() {
    let mut project = project(MeterSkin {
        segment: 4.0,
        ..MeterSkin::default()
    });
    let design = project.panels.get_mut(&Panel::Mixer).expect("микшер");
    let mut elements = design.elements.iter_mut();
    let meter = elements
        .find(|known| known.id == "meter")
        .expect("индикатор");
    let props = &mut meter.style.props;
    props.insert(Property::Width, Value::Number(50.0));
    props.insert(Property::Height, Value::Number(8.0));
    let image = overlay(&project, "meter_ol_mcp", Scale::Normal);
    let columns: Vec<u32> = (0..50)
        .filter(|x| image.get_pixel(*x, 3).0[3] > 0)
        .collect();
    let expected: Vec<u32> = (0..50).filter(|x| x % 5 == 4).collect();
    assert_eq!(columns, expected);
}

#[test]
fn a_growing_meter_is_drawn_at_its_real_height() {
    let mut project = project(MeterSkin {
        segment: 2.0,
        ..MeterSkin::default()
    });
    // Группа высотой 200 отдаёт индикатору всё, что осталось от кнопки.
    let props = |all: &[(Property, f32)]| -> Props {
        let all = all.iter();
        all.map(|(side, length)| (*side, Value::Number(*length)))
            .collect()
    };
    let small = [(Property::Width, 10.0), (Property::Height, 20.0)];
    let design = project.panels.get_mut(&Panel::Mixer).expect("микшер");
    design.style.props = props(&[(Property::Width, 80.0), (Property::Height, 300.0)]);
    design.elements.push(Element {
        id: "mute".into(),
        custom: None,
        style: Style::default(),
    });
    for element in &mut design.elements {
        element.style.props = props(&small);
        if element.id == "meter" {
            let grow = (Property::Grow, Value::Number(1.0));
            element.style.props.extend([grow]);
        }
    }
    let place = [
        (Property::X, 0.0),
        (Property::Y, 0.0),
        (Property::Width, 20.0),
        (Property::Height, 200.0),
    ];
    design.groups = vec![Group {
        id: "level".into(),
        flow: Flow::Column,
        items: vec!["meter".into(), "mute".into()],
        style: Style {
            props: props(&place),
            rules: Vec::new(),
        },
    }];
    assert_eq!(project.problems(), []);
    let image = overlay(&project, "meter_ol_mcp", Scale::Normal);
    assert_eq!(image.dimensions(), (10, 180));
    let image = overlay(&project, "meter_ol_mcp", Scale::Double);
    assert_eq!(image.dimensions(), (20, 360));
}

#[test]
fn relief_rounds_every_channel() {
    let strip = |relief: f32| {
        let skin = MeterSkin {
            relief,
            ..MeterSkin::default()
        };
        let plan = Plan::new(&project(skin));
        let sprite = plan.sprite(slot(&plan, "meter_strip_v"), Scale::Normal);
        sprite.expect("рисуется")
    };
    let light = |sprite: &Sprite, x: u32| {
        let band = sprite.cell(1);
        let pixel = band.get_pixel(x.min(band.width() - 1), band.height() - 1).0;
        pixel[..3].iter().map(|part| u32::from(*part)).sum::<u32>()
    };
    let flat = strip(0.0);
    assert_eq!(flat.format, Format::Strip(Axis::Vertical));
    let width = flat.cell(1).width();
    assert!((0..width).all(|x| light(&flat, x) == light(&flat, 0)));
    let round = strip(0.8);
    assert!(light(&round, width / 2) > light(&round, 0));
    assert!(light(&round, 0) < light(&flat, 0));
    // Края одинаковы: полоса выпуклая, а не наклонная.
    assert_eq!(light(&round, 0), light(&round, width));
}

#[test]
fn an_own_drawing_covers_the_meter() {
    let mut project = project(MeterSkin::default());
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="4" height="4"><path fill="#f00" d="M0 0h4v2H0z"/></svg>"##;
    let drawing = Drawing {
        normal: "ticks.svg".into(),
        ..Drawing::default()
    };
    let picture = Picture {
        file: Some(drawing),
        ..Picture::default()
    };
    let art = &mut project.art;
    art.files.insert("ticks.svg".into(), File::new(svg.into()));
    art.images.insert("meter_ol_mcp".into(), picture);
    assert_eq!(project.problems(), []);
    let plan = Plan::new(&project);
    assert!(!slot(&plan, "meter_ol_mcp").is_spare());
    let image = overlay(&project, "meter_ol_mcp", Scale::Normal);
    assert_eq!(image.dimensions(), (10, HEIGHT));
    assert_eq!(image.get_pixel(5, 10).0, [255, 0, 0, 255]);
    assert_eq!(image.get_pixel(5, 90).0[3], 0);
}
