//! Правка картинок, без которых REAPER обходится: начинаются они с той, которую
//! он берёт вместо них, и возвращаются к ней же.

use catalog::Format;
use project::{Drawing, File, Glyph, Icon, Paint, Picture, Project};
use theme_io::Color;

fn red() -> Paint {
    Paint::solid(Color { r: 200, g: 0, b: 0 })
}
fn blue() -> Paint {
    Paint::solid(Color { r: 0, g: 0, b: 200 })
}
const SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"/>"#;

/// Кнопка окна маршрутов и кнопка панели, которую REAPER ставит вместо неё.
const OWN: &str = "gen_mute_off";
const BASE: &str = "track_mute_off";

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// Тема, где кнопка панели красная и со своим видом.
fn project() -> (Project, String) {
    let mut project = Project::starter();
    let own = editing::own_skin(&mut project, &names(&[BASE]), Format::Button);
    editing::change_pictures(&mut project, &names(&[BASE]), |picture| {
        picture.face = Some(red());
    });
    (project, own.expect("вид есть"))
}

#[test]
fn the_look_starts_from_the_picture_of_the_panel() {
    let (mut project, look) = project();
    let skin = editing::skin_for(&project, OWN, Format::Button);
    assert_eq!(skin.map(|skin| &skin.id), Some(&look));
    editing::change_pictures(&mut project, &names(&[OWN]), |picture| {
        picture.ink = Some(blue());
    });
    let own = &project.art.images[OWN];
    assert_eq!((own.face, own.ink), (Some(red()), Some(blue())));
    assert_eq!(own.skin.as_ref(), Some(&look), "прежний вид пропал");
    assert_eq!(project.problems(), []);
}

#[test]
fn a_change_back_leaves_no_trace() {
    let (mut project, _) = project();
    let before = project.clone();
    for ink in [Some(blue()), None] {
        editing::change_pictures(&mut project, &names(&[OWN]), |picture| picture.ink = ink);
    }
    assert_eq!(project, before);
}

#[test]
fn restoring_forgets_the_picture_entirely() {
    let (mut project, _) = project();
    let before = project.clone();
    let file = project
        .art
        .add_file("own.svg", File::new(SVG.as_bytes().to_vec()));
    editing::change_pictures(&mut project, &names(&[OWN, "toolbar_bg"]), |picture| {
        picture.face = Some(blue());
        picture.draw(file.clone());
    });
    assert_eq!(project.art.images.len(), before.art.images.len() + 2);
    editing::restore_pictures(&mut project, &names(&[OWN, "toolbar_bg"]));
    assert_eq!(project, before);
}

#[test]
fn restoring_a_usual_picture_keeps_its_colors() {
    let (mut project, look) = project();
    editing::change_pictures(&mut project, &names(&[BASE]), |picture| {
        picture.glyph = Some(Glyph::Icon(Icon::Star));
        picture.file = Some(Drawing::default());
    });
    editing::restore_pictures(&mut project, &names(&[BASE]));
    let expected = Picture {
        skin: Some(look),
        face: Some(red()),
        ..Picture::default()
    };
    assert_eq!(project.art.images[BASE], expected);
}

#[test]
fn a_painted_scrollbar_gets_a_look() {
    let mut project = Project::starter();
    let paint = |project: &mut Project, image: &str, paint| {
        editing::paint(
            project,
            &names(&[image]),
            Format::Scrollbar,
            "Прокрутка",
            paint,
        );
    };
    let color = |project: &Project, image: &str| {
        let skin = editing::skin_for(project, image, Format::Scrollbar);
        skin.and_then(|skin| skin.shape.main_paint())
    };
    paint(&mut project, "scrollbar", red());
    assert_eq!(project.art.images.get("scrollbar"), None, "вид общий");
    assert_eq!(color(&project, "scrollbar_2"), Some(red()));
    paint(&mut project, "scrollbar_2", blue());
    assert_eq!(color(&project, "scrollbar"), Some(red()));
    assert_eq!(color(&project, "scrollbar_2"), Some(blue()));
    assert_eq!(project.problems(), []);
}

#[test]
fn a_background_gets_its_own_plate_when_painted() {
    let mut project = Project::starter();
    let images = names(&["tab_down", "tab_down_sel"]);
    editing::paint(&mut project, &images, Format::Backdrop, "Вкладка", red());
    let skin = editing::skin_for(&project, "tab_down_sel", Format::Backdrop);
    let paint = skin.and_then(|skin| skin.shape.main_paint());
    assert_eq!(paint, Some(red()));
    assert_eq!(project.problems(), []);
}
