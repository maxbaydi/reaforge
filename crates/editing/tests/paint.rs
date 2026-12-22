//! Быстрая правка цвета и её границы: один элемент или все такие.

use catalog::Format;
use project::{Paint, PlateSkin, Project, Role, Shape};

const ACCENT: Paint = Paint::role(Role::Accent);
const SOLO: Paint = Paint::role(Role::Solo);

fn images(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

fn mute() -> Vec<String> {
    images(&["track_mute_off", "track_mute_on"])
}

fn face(project: &Project, image: &str, format: Format) -> Option<Paint> {
    editing::skin_for(project, image, format)?
        .shape
        .main_paint()
}

#[test]
fn every_look_has_a_main_color() {
    let project = Project::starter();
    let button = &project.art.skins[0].shape;
    assert!(matches!(button, Shape::Button(skin) if button.main_paint() == Some(skin.face)));
    let item = Shape::Item(project::ItemSkin::default());
    // Клип красит REAPER, а не вид.
    assert_eq!(item.main_paint(), None);
}

#[test]
fn a_color_belongs_to_one_button() {
    let mut project = Project::starter();
    let count = project.art.skins.len();
    let common = face(&project, "track_solo_off", Format::Button);
    editing::paint(&mut project, &mute(), Format::Button, "", ACCENT);
    assert_eq!(
        face(&project, "track_mute_off", Format::Button),
        Some(ACCENT)
    );
    assert_eq!(
        face(&project, "track_mute_on", Format::Button),
        Some(ACCENT)
    );
    assert_eq!(face(&project, "track_solo_off", Format::Button), common);
    // Вторая правка меняет ту же копию, а не заводит новую.
    editing::paint(&mut project, &mute(), Format::Button, "", SOLO);
    assert_eq!(face(&project, "track_mute_off", Format::Button), Some(SOLO));
    assert_eq!(project.art.skins.len(), count + 1);
    assert_eq!(project.problems(), []);
}

#[test]
fn a_shared_look_is_known() {
    let mut project = Project::starter();
    let id = |project: &Project| {
        let skin = editing::skin_for(project, "track_mute_off", Format::Button);
        skin.unwrap().id.clone()
    };
    let common = id(&project);
    assert!(editing::is_shared(&project, &common, &mute()));
    editing::own_skin(&mut project, &mute(), Format::Button);
    let own = id(&project);
    assert!(!editing::is_shared(&project, &own, &mute()));
    // Тем же видом нарисовано второе состояние, которого среди выбранных нет.
    assert!(editing::is_shared(
        &project,
        &own,
        &images(&["track_mute_off"])
    ));
    assert!(!editing::is_shared(&project, "нет такого", &mute()));
}

#[test]
fn an_own_look_spreads_to_all() {
    let mut project = Project::starter();
    let count = project.art.skins.len();
    editing::paint(&mut project, &mute(), Format::Button, "", ACCENT);
    let skin = editing::skin_for(&project, "track_mute_off", Format::Button);
    let id = skin.unwrap().id.clone();
    editing::spread_skin(&mut project, &id);
    for image in ["track_mute_off", "track_solo_off", "mcp_mute_off"] {
        assert_eq!(
            face(&project, image, Format::Button),
            Some(ACCENT),
            "{image}"
        );
    }
    // У тулбара в шаблоне свой вид на всё окно: он остаётся.
    assert_ne!(face(&project, "toolbar_save", Format::Button), Some(ACCENT));
    assert_eq!(project.art.skins.len(), count, "копия больше не нужна");
    // Общему виду распространяться некуда.
    let before = project.clone();
    let common = project.art.skins[0].id.clone();
    editing::spread_skin(&mut project, &common);
    assert_eq!(project, before);
}

#[test]
fn a_common_look_is_painted_for_everyone() {
    let mut project = Project::starter();
    let count = project.art.skins.len();
    editing::paint_all(&mut project, &mute(), Format::Button, ACCENT);
    for image in ["track_mute_off", "track_solo_off", "mcp_mute_off"] {
        assert_eq!(
            face(&project, image, Format::Button),
            Some(ACCENT),
            "{image}"
        );
    }
    assert_eq!(project.art.skins.len(), count, "копия не нужна");
}

#[test]
fn a_background_gets_a_plate() {
    let mut project = Project::starter();
    let frame = images(&["tcp_bg", "tcp_bgsel"]);
    project.art.images.retain(|image, _| !frame.contains(image));
    assert_eq!(face(&project, "tcp_bg", Format::Backdrop), None);
    editing::paint(&mut project, &frame, Format::Backdrop, "Фон", ACCENT);
    assert_eq!(face(&project, "tcp_bg", Format::Backdrop), Some(ACCENT));
    let skin = editing::skin_for(&project, "tcp_bg", Format::Backdrop).unwrap();
    assert_eq!(skin.id, "Фон");
    // Кроме цвета, новая пластина ничего не меняет.
    let plate = PlateSkin {
        face: ACCENT,
        ..Default::default()
    };
    assert_eq!(skin.shape, Shape::Plate(plate));
    editing::paint(&mut project, &frame, Format::Backdrop, "Фон", SOLO);
    assert_eq!(face(&project, "tcp_bgsel", Format::Backdrop), Some(SOLO));
    assert_eq!(project.problems(), []);
}
