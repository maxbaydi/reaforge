//! Картинки вне панелей: тулбар, кнопки на клипах, таблицы, прокрутка.

use std::collections::BTreeMap;

use art::Plan;
use catalog::{Panel, Window, window_images};
use image::RgbaImage;
use project::{Fault, File, Icon, Project};

const PINK: [u8; 4] = [255, 0, 255, 255];
const SQUARE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M2 2h20v20H2z"/></svg>"#;

fn files(project: &Project) -> BTreeMap<String, RgbaImage> {
    let files = Plan::new(project).files().expect("картинки рисуются");
    let decode = |bytes: Vec<u8>| image::load_from_memory(&bytes).unwrap().into_rgba8();
    files
        .into_iter()
        .map(|(path, png)| (path, decode(png)))
        .collect()
}

fn size(image: &RgbaImage) -> (u32, u32) {
    image.dimensions()
}

#[test]
fn every_window_picture_is_drawn_in_every_scale() {
    let files = files(&Project::starter());
    for known in window_images().filter(|known| !known.is_extra) {
        let frame = |factor: f32| {
            let pixels = |length: f32| (length * factor).round() as u32;
            (pixels(known.width) * 3, pixels(known.height))
        };
        let name = known.name;
        assert_eq!(size(&files[&format!("{name}.png")]), frame(1.0), "{name}");
        // Кнопкам на клипах REAPER берёт крупную картинку из файла рядом.
        let is_item = known.window == Window::Items;
        let hidpi = files.get(&format!("{name}_hidpi.png"));
        assert_eq!(hidpi.map(size), is_item.then(|| frame(2.0)), "{name}");
        let double = files.get(&format!("200/{name}.png"));
        assert_eq!(double.map(size), (!is_item).then(|| frame(2.0)), "{name}");
    }
}

#[test]
fn every_window_button_has_its_own_look() {
    let project = Project::starter();
    let files = files(&project);
    let blank = &files["toolbar_blank.png"];
    for known in window_images().filter(|known| known.window == Window::Toolbar) {
        if known.name != "toolbar_blank" {
            assert_ne!(
                &files[&format!("{}.png", known.name)],
                blank,
                "{}",
                known.name
            );
        }
    }
    for pair in [
        "toolbar_grid",
        "toolbar_snap",
        "item_mute",
        "table_solo",
        "lane_solo",
    ] {
        assert_ne!(
            files[&format!("{pair}_off.png")],
            files[&format!("{pair}_on.png")],
            "{pair}"
        );
    }
    let mut names: Vec<&str> = window_images().map(|known| known.name).collect();
    let panels = Panel::ALL.into_iter().flat_map(catalog::elements);
    let panels = panels.flat_map(|element| element.images);
    names.extend(panels.map(|image| image.name));
    names.sort_unstable();
    assert!(
        !names
            .windows(2)
            .any(|pair| pair[0] == pair[1] && pair[0].starts_with("toolbar"))
    );
}

#[test]
fn scrollbar_follows_the_map_of_reaper() {
    let files = files(&Project::starter());
    let image = &files["scrollbar.png"];
    assert_eq!(size(image), (204, 238));
    let pink = |x: u32, y: u32| image.get_pixel(x, y).0 == PINK;
    // Линии, которые не дают растянуть края: по одной на полосу и ползунок.
    for (from, to, count) in [
        ((0, 35), (204, 36), 2),
        ((168, 37), (169, 238), 2),
        ((0, 89), (167, 90), 3),
        ((52, 91), (53, 238), 3),
    ] {
        let points = (from.1..to.1).flat_map(|y| (from.0..to.0).map(move |x| (x, y)));
        let marks: Vec<bool> = points.map(|(x, y)| pink(x, y)).collect();
        let starts = marks.windows(2).filter(|pair| !pair[0] && pair[1]).count();
        assert_eq!(starts + usize::from(marks[0]), count, "{from:?}");
    }
    let solid = |x: u32, y: u32| image.get_pixel(x, y)[3] == 255;
    for (x, y) in [
        (100, 8),
        (100, 25),
        (178, 140),
        (80, 45),
        (8, 160),
        (120, 125),
    ] {
        assert!(solid(x, y), "{x} {y}");
    }
    assert_ne!(
        image.get_pixel(80, 45),
        image.get_pixel(80, 62),
        "под указателем светлее"
    );
}

#[test]
fn a_set_of_signs_replaces_every_button() {
    let mut project = Project::starter();
    let before = files(&project);
    let square = File::new(SQUARE.as_bytes().to_vec());
    project.art.files.insert("square.svg".into(), square);
    project.art.signs.insert(Icon::Mute, "square.svg".into());
    assert_eq!(project.problems(), []);
    let after = files(&project);
    for name in [
        "track_mute_off",
        "track_mute_on",
        "item_mute_on",
        "table_mute_off",
    ] {
        let path = format!("{name}.png");
        assert_ne!(before[&path], after[&path], "{name}");
    }
    assert_eq!(before["track_solo_off.png"], after["track_solo_off.png"]);

    project.art.signs.insert(Icon::Solo, "missing.svg".into());
    let problems = project.problems();
    assert_eq!(problems[0].fault, Fault::UnknownFile("missing.svg".into()));
}

#[test]
fn a_window_may_have_its_own_skin() {
    let mut project = Project::starter();
    project.art.windows.clear();
    let before = files(&project);
    project
        .art
        .windows
        .insert(Window::Toolbar, "Без рамки".into());
    assert_eq!(project.problems(), []);
    let after = files(&project);
    assert_ne!(before["toolbar_save.png"], after["toolbar_save.png"]);
    assert_eq!(before["item_mute_on.png"], after["item_mute_on.png"]);
    project.art.windows.insert(Window::Items, "Фейдер".into());
    let problems = project.problems();
    assert_eq!(problems[0].fault, Fault::UnknownSkin("Фейдер".into()));
}
