//! Стыки кнопок: сторона, к которой примыкает соседняя кнопка, не скругляется,
//! и несколько кнопок читаются как одна группа.

use std::collections::BTreeMap;

use art::Plan;
use image::RgbaImage;
use project::{ButtonSkin, Project, Scale, Shape};
use theme_io::Sliced;

const BUTTON: &str = "track_mute_off";
/// Скругление заметно больше одного пикселя при любом масштабе.
const RADIUS: f32 = 6.0;

/// Шаблон, у которого все кнопки плоские, без рамки и тени, с такими стыками.
fn project(joints: impl Fn(&mut ButtonSkin)) -> Project {
    let mut project = Project::starter();
    for skin in &mut project.art.skins {
        if let Shape::Button(button) = &mut skin.shape {
            button.radius = RADIUS;
            button.border_width = 0.0;
            button.relief = 0.0;
            button.shadow = 0.0;
            button.inset = 0.0;
            joints(button);
        }
    }
    assert_eq!(project.problems(), []);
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

fn path(scale: Scale) -> String {
    match scale {
        Scale::Normal => format!("{BUTTON}.png"),
        _ => format!("{}/{BUTTON}.png", scale.percent()),
    }
}

/// Закрашен ли каждый угол обычного кадра: слева сверху, справа сверху, справа
/// снизу, слева снизу.
fn corners(project: &Project, scale: Scale) -> [bool; 4] {
    let files = files(project);
    let [normal, ..] = Sliced::new(files[&path(scale)].clone()).button();
    let (right, bottom) = (normal.width() - 1, normal.height() - 1);
    let is_filled = |x, y| normal.get_pixel(x, y)[3] > 200;
    [
        is_filled(0, 0),
        is_filled(right, 0),
        is_filled(right, bottom),
        is_filled(0, bottom),
    ]
}

#[test]
fn a_lone_button_is_round_on_every_corner() {
    let project = project(|_| {});
    for scale in Scale::ALL {
        assert_eq!(corners(&project, scale), [false; 4], "{scale:?}");
    }
}

#[test]
fn a_side_with_a_neighbour_is_square() {
    let first = project(|button| button.flat_right = true);
    let last = project(|button| button.flat_left = true);
    for scale in Scale::ALL {
        assert_eq!(
            corners(&first, scale),
            [false, true, true, false],
            "{scale:?}"
        );
        assert_eq!(
            corners(&last, scale),
            [true, false, false, true],
            "{scale:?}"
        );
    }
}

#[test]
fn a_button_between_two_others_is_a_plain_rectangle() {
    let middle = project(|button| {
        button.flat_left = true;
        button.flat_right = true;
    });
    assert_eq!(corners(&middle, Scale::Normal), [true; 4]);
}

#[test]
fn a_block_of_four_keeps_only_its_outer_corners() {
    let top_left = project(|button| {
        button.flat_right = true;
        button.flat_bottom = true;
    });
    let bottom_right = project(|button| {
        button.flat_left = true;
        button.flat_top = true;
    });
    for scale in Scale::ALL {
        let outer = corners(&top_left, scale);
        assert_eq!(outer, [false, true, true, true], "{scale:?}");
        let outer = corners(&bottom_right, scale);
        assert_eq!(outer, [true, true, false, true], "{scale:?}");
    }
}

#[test]
fn joints_do_not_change_the_middle_of_the_button() {
    let lone = files(&project(|_| {}));
    let joined = files(&project(|button| button.flat_right = true));
    let name = path(Scale::Normal);
    let (lone, joined) = (&lone[&name], &joined[&name]);
    assert_eq!(lone.dimensions(), joined.dimensions());
    let height = lone.height();
    // Первый кадр: всё, кроме правого края, осталось прежним.
    let frame = lone.width() / 3;
    for y in 0..height {
        for x in 0..frame - RADIUS as u32 - 1 {
            assert_eq!(lone.get_pixel(x, y), joined.get_pixel(x, y), "{x} {y}");
        }
    }
}
