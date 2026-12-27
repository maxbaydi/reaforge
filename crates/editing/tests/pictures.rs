//! Рисунок на панели: добавление, копия и уборка за удалённым.

use catalog::{Panel, Property, custom_image};
use editing::New;
use project::{Custom, Drawing, File, Picture, Project, Value};

const SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"/>"#;

fn image(id: &str) -> String {
    custom_image(Panel::Track, id)
}

/// Тема с рисунком на панели трека, у которого есть свой файл.
fn project() -> (Project, String) {
    let mut project = Project::starter();
    let design = project.panels.get_mut(&Panel::Track).expect("трек");
    let id = editing::add(design, Panel::Track, New::Picture, None);
    let file = File::new(SVG.as_bytes().to_vec());
    let picture = Picture {
        file: Some(Drawing {
            normal: project.art.add_file("wood.svg", file),
            ..Drawing::default()
        }),
        ..Picture::default()
    };
    project.art.images.insert(image(&id), picture);
    assert_eq!(project.problems(), []);
    (project, id)
}

fn remove(project: &mut Project, id: &str) {
    let design = project.panels.get_mut(&Panel::Track).expect("трек");
    editing::remove(design, &[id.to_owned()]);
    project.tidy_images();
}

#[test]
fn a_new_picture_lies_in_the_middle_above_the_rest() {
    let (project, id) = project();
    assert_eq!(id, "custom.picture1");
    let design = &project.panels[&Panel::Track];
    let element = &design.elements[0];
    assert!(element.id == id && element.is_picture());
    let number = |props: &project::Props, side| match props.get(&side) {
        Some(Value::Number(value)) => *value,
        _ => panic!("нет значения {side:?}"),
    };
    let props = &element.style.props;
    let middle = number(props, Property::X) + number(props, Property::Width) / 2.0;
    let whole = number(&design.style.props, Property::Width);
    assert!((middle - whole / 2.0).abs() <= 1.0);
    // Ни шрифта, ни цвета букв: надписи на рисунке ещё нет.
    assert!(!props.contains_key(&Property::Font) && !props.contains_key(&Property::Color));
}

#[test]
fn a_removed_picture_takes_its_drawing_away() {
    let (mut project, id) = project();
    remove(&mut project, &id);
    assert_eq!(project.problems(), [], "осталась картинка без элемента");
    assert!(!project.art.images.contains_key(&image(&id)));
    assert!(!project.art.files.contains_key("wood.svg"));
}

#[test]
fn the_same_goes_for_a_button() {
    let mut project = Project::starter();
    let design = project.panels.get_mut(&Panel::Track).expect("трек");
    let id = editing::add(design, Panel::Track, New::Button, None);
    let look = Picture {
        face: Some(project::Paint::role(project::Role::Accent)),
        ..Picture::default()
    };
    project.art.images.insert(image(&id), look);
    remove(&mut project, &id);
    assert_eq!(project.problems(), []);
}

#[test]
fn images_of_reaper_itself_stay() {
    let (mut project, id) = project();
    project
        .art
        .images
        .insert("track_mute_on".into(), Picture::default());
    let design = project.panels.get_mut(&Panel::Track).expect("трек");
    editing::remove(design, &["mute".to_owned()]);
    project.tidy_images();
    assert!(project.art.images.contains_key("track_mute_on"));
    assert!(project.art.images.contains_key(&image(&id)));
}

#[test]
fn a_switched_off_picture_is_remembered() {
    let (mut project, id) = project();
    let own = |project: &mut Project, change: &dyn Fn(&mut Custom)| {
        let design = project.panels.get_mut(&Panel::Track).expect("трек");
        let element = design.elements.iter_mut().find(|known| known.id == id);
        change(
            element
                .and_then(|known| known.custom.as_mut())
                .expect("свой"),
        );
        project.tidy_images();
    };
    own(&mut project, &|custom| custom.picture = false);
    assert_eq!(project.problems(), []);
    assert!(project.art.images.contains_key(&image(&id)));
    own(&mut project, &|custom| custom.picture = true);
    assert!(project.panels[&Panel::Track].elements[0].is_picture());
}

#[test]
fn a_copy_looks_the_same() {
    let (mut project, id) = project();
    let copy = editing::copy(&mut project, Panel::Track, &id).expect("копия");
    assert_eq!(copy, "custom.picture2");
    let images = &project.art.images;
    assert_eq!(images.get(&image(&copy)), images.get(&image(&id)));
    // Дальше копия живёт сама: у образца ничего не меняется.
    remove(&mut project, &id);
    assert!(project.art.files.contains_key("wood.svg"));
    assert_eq!(project.problems(), []);
    assert_eq!(editing::copy(&mut project, Panel::Track, "mute"), None);
}
