//! Правка того, что общее у всей темы: виды, картинки, шрифты, параметры.

use catalog::{Format, Operator, Panel, Property, Window};
use editing::{
    add_font, add_parameter, add_skin, change_pictures, own_skin, remove_font, remove_parameter,
    remove_skin, rename_parameter, rename_skin, skin_for,
};
use project::{
    ButtonSkin, Condition, Glyph, Icon, MAX_FONTS, Picture, PlateSkin, Project, Rule, Shape, Value,
    suits,
};

const MUTE: &str = "track_mute_on";
const SAVE: &str = "toolbar_save";

fn names(images: &[&str]) -> Vec<String> {
    images.iter().map(|name| (*name).to_owned()).collect()
}

fn skin_id<'a>(project: &'a Project, image: &str) -> &'a str {
    &skin_for(project, image, Format::Button).unwrap().id
}

#[test]
fn a_picture_takes_the_nearest_skin() {
    let mut project = Project::starter();
    assert_eq!(skin_id(&project, MUTE), "Кнопка");
    assert_eq!(skin_id(&project, "transport_play"), "Транспорт");
    assert_eq!(skin_id(&project, SAVE), "Тулбар", "вид окна");
    project.art.windows.remove(&Window::Toolbar);
    assert_eq!(skin_id(&project, SAVE), "Кнопка");
    assert_eq!(
        skin_for(&project, "tcp_vol_knob_stack", Format::Knob)
            .unwrap()
            .id,
        "Ручка"
    );
    project.art.skins.clear();
    assert_eq!(skin_for(&project, MUTE, Format::Button), None);
}

#[test]
fn only_differences_from_the_common_look_are_kept() {
    let mut project = Project::starter();
    let known = project.art.images.len();
    let both = names(&["track_mute_off", MUTE]);
    let moon = Glyph::Icon(Icon::Star);
    change_pictures(&mut project, &both, |picture| {
        picture.glyph = Some(moon.clone())
    });
    assert_eq!(project.art.images.len(), known + 2);
    change_pictures(&mut project, &both, |picture| *picture = Picture::default());
    assert_eq!(project.art.images.len(), known, "пустые записи не остаются");

    // Рисунок, который больше никому не нужен, уходит вместе с картинкой.
    let file = project::File::new(b"<svg/>".to_vec());
    project.art.files.insert("moon.svg".into(), file);
    let glyph = Glyph::File("moon.svg".into());
    change_pictures(&mut project, &both, |picture| {
        picture.glyph = Some(glyph.clone())
    });
    assert_eq!(project.art.files.len(), 1);
    change_pictures(&mut project, &both[..1], |picture| picture.glyph = None);
    assert_eq!(project.art.files.len(), 1, "нужен второй картинке");
    change_pictures(&mut project, &both[1..], |picture| picture.glyph = None);
    assert_eq!(project.art.files.len(), 0);
}

#[test]
fn a_separate_skin_belongs_to_the_chosen_pictures() {
    let mut project = Project::starter();
    let id = own_skin(&mut project, &names(&[MUTE]), Format::Button).unwrap();
    assert_eq!(id, "Кнопка 2");
    assert_eq!(skin_id(&project, MUTE), id);
    assert_eq!(skin_id(&project, "track_solo_on"), "Кнопка");
    assert_eq!(project.problems(), []);

    assert!(!rename_skin(&mut project, &id, "Тулбар"), "имя занято");
    assert!(rename_skin(&mut project, &id, "Мьют"));
    assert!(rename_skin(&mut project, "Тулбар", "Окна"));
    assert_eq!(
        (skin_id(&project, MUTE), skin_id(&project, SAVE)),
        ("Мьют", "Окна")
    );
    assert_eq!(project.problems(), []);

    remove_skin(&mut project, "Мьют");
    remove_skin(&mut project, "Окна");
    assert_eq!(
        (skin_id(&project, MUTE), skin_id(&project, SAVE)),
        ("Кнопка", "Кнопка")
    );
    assert_eq!(project.problems(), []);
}

#[test]
fn removing_a_font_renumbers_the_rest() {
    let mut project = Project::starter();
    let fonts = |project: &Project| -> Vec<f32> {
        let mut used = Vec::new();
        for design in project.panels.values() {
            for element in &design.elements {
                if let Some(Value::Number(number)) = element.style.props.get(&Property::Font) {
                    used.push(*number);
                }
            }
        }
        used
    };
    let design = project.panels.get_mut(&Panel::Track).unwrap();
    let element = design
        .elements
        .iter_mut()
        .find(|element| element.id == "recinput");
    let props = &mut element.unwrap().style.props;
    props.insert(Property::Font, Value::Number(3.0));
    let before = fonts(&project);
    assert!([1.0, 2.0, 3.0].iter().all(|number| before.contains(number)));
    remove_font(&mut project, 1);
    let moved = |number: &f32| match *number as i32 {
        2 => 1.0,
        3 => 2.0,
        _ => *number,
    };
    assert_eq!(
        fonts(&project),
        before.iter().map(moved).collect::<Vec<_>>()
    );
    assert_eq!(project.fonts.len(), 2);
    assert_eq!(project.problems(), []);
    while project.fonts.len() < MAX_FONTS {
        add_font(&mut project);
    }
    add_font(&mut project);
    assert_eq!(project.fonts.len(), MAX_FONTS);
    for _ in 0..MAX_FONTS {
        remove_font(&mut project, 0);
    }
    assert_eq!(project.fonts.len(), 1, "последний шрифт остаётся");
    assert_eq!(project.problems(), []);
}

#[test]
fn a_removed_parameter_leaves_its_default_behaviour() {
    let mut project = Project::starter();
    let id = add_parameter(&mut project, "Широкие имена");
    assert_eq!(project.problems(), []);
    let parameter = project
        .parameters
        .iter_mut()
        .find(|known| known.id == id)
        .unwrap();
    assert_eq!(
        (parameter.title.as_str(), parameter.default),
        ("Широкие имена", 0)
    );
    let rule = |operator, value, width: f32| Rule {
        when: vec![
            Condition::Parameter(id.clone(), operator, value),
            Condition::Height(Operator::Less, 40.0),
        ],
        set: [(Property::Width, Value::Number(width))].into(),
    };
    let rules = [
        rule(Operator::Equal, 1, 10.0),
        rule(Operator::Equal, 0, 20.0),
    ];
    let mute = |project: &mut Project| {
        let design = project.panels.get_mut(&Panel::Track).unwrap();
        let mut elements = design.elements.iter_mut();
        elements
            .find(|element| element.id == "mute")
            .unwrap()
            .style
            .rules
            .clone()
    };
    let old = mute(&mut project).len();
    let design = project.panels.get_mut(&Panel::Track).unwrap();
    let element = design
        .elements
        .iter_mut()
        .find(|element| element.id == "mute")
        .unwrap();
    element.style.rules.extend(rules);

    assert!(
        !rename_parameter(&mut project, &id, "w"),
        "имя занято REAPER"
    );
    assert!(rename_parameter(&mut project, &id, "wide_names"));
    assert_eq!(project.problems(), []);
    remove_parameter(&mut project, "wide_names");
    assert_eq!(project.problems(), []);
    let left = &mute(&mut project)[old..];
    assert_eq!(
        left.len(),
        1,
        "правило, которое по умолчанию не действовало, ушло"
    );
    assert_eq!(left[0].when, [Condition::Height(Operator::Less, 40.0)]);
}

#[test]
fn plate_is_put_on_by_choice() {
    let mut project = Project::starter();
    project.art.images.clear();
    project
        .art
        .skins
        .retain(|skin| !suits(&skin.shape, Format::Backdrop));
    let images = ["tcp_bg", "tcp_bgsel"].map(str::to_owned);
    let plate = Shape::Plate(PlateSkin::default());

    // Первая пластина не становится общей: фоны без вида остаются прозрачными.
    let first = add_skin(&mut project, &images, "Панель", plate.clone());
    assert_eq!(first, "Панель");
    assert_eq!(
        skin_for(&project, "tcp_bg", Format::Backdrop).unwrap().id,
        "Панель"
    );
    assert_eq!(skin_for(&project, "mcp_bg", Format::Backdrop), None);

    // Занятое имя получает номер.
    let second = add_skin(&mut project, &["mcp_bg".to_owned()], "Панель", plate);
    assert_eq!(second, "Панель 2");
    assert_eq!(
        skin_for(&project, "mcp_bg", Format::Backdrop).unwrap().id,
        "Панель 2"
    );
    remove_skin(&mut project, "Панель");
    assert_eq!(skin_for(&project, "tcp_bg", Format::Backdrop), None);
    assert_eq!(project.problems(), []);

    // Кнопкам вид подходит и так: в картинках он не записывается.
    project.art.skins.clear();
    let button = Shape::Button(ButtonSkin::default());
    add_skin(
        &mut project,
        &["track_mute_on".to_owned()],
        "Клавиша",
        button,
    );
    assert!(!project.art.images.contains_key("track_mute_on"));
    assert!(skin_for(&project, "track_mute_on", Format::Button).is_some());
}
