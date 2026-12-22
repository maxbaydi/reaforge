//! Файл проекта: чтение, запись, версии и проверка содержимого.

use std::fs;

use catalog::{Flag, Operator, Panel, Property};
use project::{Condition, Fault, LoadError, Paint, Project, Value};
use theme_io::Color;

const SMALL: &str = r##"{
  "format": 1,
  "name": "Проба",
  "fonts": [{"face": "Inter", "size": 12, "weight": 500}],
  "parameters": [{"id": "compact", "title": "Компактно", "default": 0, "min": 0, "max": 1}],
  "panels": {
    "track": {
      "layouts": ["Узкий"],
      "props": {"width": 300, "height": 72},
      "elements": [
        {"id": "mute", "props": {"x": 4, "width": 20, "height": 20, "anchor-left": 0.5}},
        {
          "id": "label",
          "props": {"font": 1, "color": "#fff", "background": "#11223380"},
          "rules": [
            {"when": [{"height": ["<", 40]}], "set": {"visible": false}},
            {
              "when": [{"flag": ["colored", true]}, {"layout": "Узкий"}],
              "set": {"background": "track/80"}
            },
            {"when": [{"parameter": ["compact", "==", 1]}], "set": {"width": 60}}
          ]
        },
        {"id": "custom.logo", "custom": {"text": "ReaForge"}, "props": {"width": 60}}
      ],
      "groups": [{"id": "buttons", "flow": "row", "items": ["mute"], "props": {"gap": 2}}]
    }
  }
}"##;

fn small() -> Project {
    Project::from_json(SMALL).expect("проба читается")
}

/// Ошибки пробы после правки, вместе с тем, к чему они относятся.
fn faults(change: impl FnOnce(&mut Project)) -> Vec<(String, Fault)> {
    let mut project = small();
    change(&mut project);
    let problems = project.problems();
    problems
        .into_iter()
        .map(|problem| (problem.subject, problem.fault))
        .collect()
}

fn track(project: &mut Project) -> &mut project::Design {
    project.panels.get_mut(&Panel::Track).expect("панель трека")
}

#[test]
fn reads_values_rules_and_groups() {
    let project = small();
    assert_eq!(project.problems(), []);
    let design = &project.panels[&Panel::Track];
    let mute = &design.elements[0].style.props;
    assert_eq!(mute[&Property::AnchorLeft], Value::Number(0.5));

    let label = &design.elements[1].style;
    let white = Paint::Fixed {
        color: Color::new(255, 255, 255),
        alpha: 255,
    };
    assert_eq!(label.props[&Property::Color], Value::Paint(white));
    assert_eq!(
        label.props[&Property::Background],
        Value::Paint(Paint::Fixed {
            color: Color::new(0x11, 0x22, 0x33),
            alpha: 0x80
        })
    );
    assert_eq!(
        label.rules[0].when,
        [Condition::Height(Operator::Less, 40.0)]
    );
    assert_eq!(
        label.rules[1].when,
        [
            Condition::Flag(Flag::Colored, true),
            Condition::Layout("Узкий".into())
        ]
    );
    assert_eq!(
        label.rules[1].set[&Property::Background],
        Value::Paint(Paint::Track { alpha: 0x80 })
    );
    assert_eq!(design.groups[0].items, ["mute"]);
}

#[test]
fn survives_a_round_trip() {
    let project = small();
    let text = project.to_json();
    assert_eq!(Project::from_json(&text).unwrap(), project);
    // Целые числа пишутся целыми: файл удобно читать и сравнивать.
    assert!(text.contains("\"width\": 300") && !text.contains("300.0"));
}

#[test]
fn saves_and_loads_a_file() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("Моя тема.reaforge.json");
    fs::write(&path, "старое").unwrap();
    small().save(&path).unwrap();
    assert_eq!(Project::load(&path).unwrap(), small());
    let left: Vec<_> = fs::read_dir(folder.path()).unwrap().collect();
    assert_eq!(left.len(), 1, "временных файлов не осталось");
}

#[test]
fn refuses_foreign_and_newer_files() {
    let missing = Project::load("нет такого файла".as_ref());
    assert!(matches!(missing, Err(LoadError::Io { .. })));
    assert!(matches!(Project::from_json("{"), Err(LoadError::Syntax(_))));
    assert!(matches!(
        Project::from_json(r#"{"name": "без версии"}"#),
        Err(LoadError::NotAProject)
    ));
    let newer = SMALL.replace("\"format\": 1", "\"format\": 99");
    assert!(matches!(
        Project::from_json(&newer),
        Err(LoadError::Newer { found: 99, .. })
    ));
}

#[test]
fn refuses_a_broken_color() {
    let broken = SMALL.replace("\"#fff\"", "\"белый\"");
    let error = Project::from_json(&broken).unwrap_err().to_string();
    assert!(error.contains("белый"), "{error}");
}

#[test]
fn reports_unknown_and_repeated_elements() {
    let found = faults(|project| track(project).elements[0].id = "mutee".into());
    assert!(found.contains(&("mutee".into(), Fault::UnknownElement)));
    assert!(found.contains(&("buttons".into(), Fault::UnknownItem("mute".into()))));

    let found = faults(|project| {
        let copy = track(project).elements[0].clone();
        track(project).elements.push(copy);
    });
    assert_eq!(found, [("mute".into(), Fault::Repeated)]);

    let found = faults(|project| track(project).elements[2].custom = None);
    assert_eq!(found, [("custom.logo".into(), Fault::NoCustomPart)]);
}

#[test]
fn reports_properties_the_element_does_not_have() {
    let found = faults(|project| {
        let mute = &mut track(project).elements[0].style;
        mute.props.insert(Property::Font, Value::Number(1.0));
        mute.props.insert(Property::X, Value::Flag(true));
        mute.props.insert(Property::Y, Value::Number(f32::NAN));
    });
    let mute = |fault| ("mute".to_owned(), fault);
    assert_eq!(
        found,
        [
            mute(Fault::WrongValue(Property::X)),
            mute(Fault::WrongValue(Property::Y)),
            mute(Fault::NoSuchProperty(Property::Font)),
        ]
    );
    let found = faults(|project| project.fonts.clear());
    assert_eq!(found, [("label".into(), Fault::MissingFont(1))]);
}

#[test]
fn reports_conditions_that_cannot_hold() {
    let found = faults(|project| {
        track(project).layouts.clear();
        project.parameters.clear();
        track(project).elements[1].style.rules[1].when[0] = Condition::Flag(Flag::Docked, true);
    });
    let label = |fault| ("label".to_owned(), fault);
    assert_eq!(
        found,
        [
            label(Fault::NoSuchFlag(Flag::Docked)),
            label(Fault::UnknownLayout("Узкий".into())),
            label(Fault::UnknownParameter("compact".into())),
        ]
    );
}

#[test]
fn reports_groups_that_cannot_be_built() {
    let found = faults(|project| {
        let mut second = track(project).groups[0].clone();
        second.id = "more".into();
        second.items.push("more".into());
        track(project).groups.push(second);
    });
    assert_eq!(
        found,
        [
            ("more".into(), Fault::SharedItem("mute".into())),
            ("more".into(), Fault::GroupLoop),
        ]
    );
}

#[test]
fn reports_names_walter_cannot_hold() {
    let found = faults(|project| {
        project.parameters[0].id = "w".into();
        track(project).elements[1].style.rules.pop();
        track(project).layouts.push("Узкий 150%".into());
        track(project).layouts.push("с \"кавычкой\"".into());
    });
    assert_eq!(
        found,
        [
            ("w".into(), Fault::BadParameter),
            ("Узкий 150%".into(), Fault::BadLayoutName),
            ("с \"кавычкой\"".into(), Fault::BadLayoutName),
        ]
    );
}

#[test]
fn font_files_survive_saving() {
    let mut project = Project::starter();
    assert!(
        !project.to_json().contains("font-files"),
        "пустого списка в файле нет"
    );
    let bytes: Vec<u8> = (0..=255).collect();
    let file = project::FontFile::new(bytes.clone());
    project.font_files.insert("Georgia".into(), file);
    let read = Project::from_json(&project.to_json()).unwrap();
    assert_eq!(read, project);
    assert_eq!(read.font_files["Georgia"].bytes(), bytes);
}
