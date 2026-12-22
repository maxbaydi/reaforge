//! Выбор вида темы для картинок: один из уже нарисованных видов вместо общего.

use catalog::{Axis, Format};
use editing::{add_skin, own_skin, skin_for, wear_skin};
use project::{PlateSkin, Project, Shape};

const GROOVE: Format = Format::Groove(Axis::Horizontal);
const VOLUME: [&str; 2] = ["tcp_volbg", "tcp_volthumb"];
const PAN: [&str; 2] = ["tcp_panbg", "tcp_panthumb"];
const MUTE: &str = "track_mute_on";
const SAVE: &str = "toolbar_save";
const NAME: &str = "tcp_fxlist_bg";

fn names(images: &[&str]) -> Vec<String> {
    images.iter().map(|name| (*name).to_owned()).collect()
}

fn look<'a>(project: &'a Project, image: &str, format: Format) -> Option<&'a str> {
    skin_for(project, image, format).map(|skin| skin.id.as_str())
}

/// Тема с двумя видами фейдера: общим и отдельным у громкости.
fn two_faders() -> (Project, String) {
    let mut project = Project::starter();
    let thin = own_skin(&mut project, &names(&VOLUME), GROOVE).unwrap();
    (project, thin)
}

#[test]
fn pictures_take_another_look_of_the_theme() {
    let (mut project, thin) = two_faders();
    assert_eq!(look(&project, PAN[0], GROOVE), Some("Фейдер"));
    wear_skin(&mut project, &names(&PAN), GROOVE, Some(&thin));
    for image in PAN.into_iter().chain(VOLUME) {
        assert_eq!(
            look(&project, image, GROOVE),
            Some(thin.as_str()),
            "{image}"
        );
    }
    assert_eq!(look(&project, "mcp_volbg", GROOVE), Some("Фейдер"));
    assert_eq!(project.problems(), []);
}

#[test]
fn the_common_look_is_not_written_down() {
    let (mut project, thin) = two_faders();
    let before = project.art.images.len();
    wear_skin(&mut project, &names(&PAN), GROOVE, Some("Фейдер"));
    assert_eq!(
        project.art.images.len(),
        before,
        "общий вид действует и так"
    );

    wear_skin(&mut project, &names(&PAN), GROOVE, Some(&thin));
    assert_eq!(project.art.images.len(), before + PAN.len());
    wear_skin(&mut project, &names(&PAN), GROOVE, Some("Фейдер"));
    assert_eq!(project.art.images.len(), before, "запись о виде ушла");
    assert_eq!(look(&project, PAN[0], GROOVE), Some("Фейдер"));

    wear_skin(&mut project, &names(&VOLUME), GROOVE, None);
    assert_eq!(look(&project, VOLUME[0], GROOVE), Some("Фейдер"));
}

#[test]
fn the_look_of_a_window_acts_without_a_choice() {
    let mut project = Project::starter();
    let before = project.art.images.len();
    let save = names(&[SAVE]);
    wear_skin(&mut project, &save, Format::Button, Some("Тулбар"));
    assert_eq!(project.art.images.len(), before, "это вид её окна");

    wear_skin(&mut project, &save, Format::Button, Some("Кнопка"));
    assert_eq!(look(&project, SAVE, Format::Button), Some("Кнопка"));
    assert_eq!(
        project.art.images.len(),
        before + 1,
        "общий вид здесь — выбор"
    );

    // У кнопки трека общий вид действует сам, а вид тулбара — выбор.
    let both = names(&[SAVE, MUTE]);
    wear_skin(&mut project, &both, Format::Button, Some("Тулбар"));
    assert_eq!(look(&project, SAVE, Format::Button), Some("Тулбар"));
    assert_eq!(look(&project, MUTE, Format::Button), Some("Тулбар"));
    assert_eq!(project.art.images.len(), before + 1);
    assert_eq!(project.problems(), []);
}

#[test]
fn a_background_puts_a_plate_on_and_takes_it_off() {
    let mut project = Project::starter();
    let name = names(&[NAME]);
    assert_eq!(look(&project, NAME, Format::Backdrop), None);
    wear_skin(&mut project, &name, Format::Backdrop, Some("Панель"));
    assert_eq!(look(&project, NAME, Format::Backdrop), Some("Панель"));

    let plate = Shape::Plate(PlateSkin::default());
    let card = add_skin(&mut project, &names(&["tcp_bg"]), "Карточка", plate);
    wear_skin(&mut project, &name, Format::Backdrop, Some(&card));
    assert_eq!(look(&project, NAME, Format::Backdrop), Some("Карточка"));

    wear_skin(&mut project, &name, Format::Backdrop, None);
    assert_eq!(look(&project, NAME, Format::Backdrop), None);
    assert_eq!(look(&project, "tcp_bg", Format::Backdrop), Some("Карточка"));
    assert_eq!(project.problems(), []);
}

#[test]
fn a_look_that_does_not_fit_changes_nothing() {
    let (mut project, thin) = two_faders();
    let before = project.clone();
    // Вида с таким именем нет, а ручкой и пластиной фейдер не нарисовать.
    for id in ["Нет такого", "Ручка", "Панель"] {
        wear_skin(&mut project, &names(&VOLUME), GROOVE, Some(id));
        assert_eq!(project, before, "{id}");
    }
    wear_skin(&mut project, &names(&[MUTE]), Format::Button, Some(&thin));
    assert_eq!(project, before, "кнопку фейдером не нарисовать");
    wear_skin(&mut project, &[], GROOVE, Some("Фейдер"));
    assert_eq!(project, before, "картинок нет");
}

#[test]
fn other_differences_of_a_picture_stay() {
    let mut project = Project::starter();
    let record = names(&["transport_record"]);
    let ink = project.art.images["transport_record"].ink;
    assert!(ink.is_some(), "у записи свой цвет иконки");
    wear_skin(&mut project, &record, Format::Button, Some("Кнопка"));
    assert_eq!(
        look(&project, "transport_record", Format::Button),
        Some("Кнопка")
    );
    assert_eq!(project.art.images["transport_record"].ink, ink);
    wear_skin(&mut project, &record, Format::Button, None);
    assert_eq!(project.art.images["transport_record"].ink, ink);
    assert_eq!(project.art.images["transport_record"].skin, None);
}
