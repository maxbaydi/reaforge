//! Настройки вида самого REAPER, которые тема просит включить.

use std::collections::HashSet;

use catalog::{Change, View};
use project::{Fault, Project};

const CHOSEN: &str = r#"{
  "format": 1,
  "name": "Проба",
  "fonts": [{"face": "Inter", "size": 12, "weight": 500}],
  "reaper": {"grid-order": "under", "clip-name": "inside"}
}"#;

fn chosen() -> Project {
    Project::from_json(CHOSEN).expect("проба читается")
}

/// То в REAPER, что меняет этот шаг.
fn subject(change: &Change) -> String {
    match *change {
        Change::Variable(name, _) => name.to_owned(),
        Change::Toggle(action, _) => action.to_string(),
        Change::Pick(_, among) => format!("{among:?}"),
    }
}

#[test]
fn every_setting_has_a_default_and_something_else_to_choose() {
    for view in View::ALL {
        let choices = view.choices();
        assert!(choices.len() >= 2, "{view:?}: выбирать не из чего");
        let ids: HashSet<&str> = choices.iter().map(|choice| choice.id).collect();
        assert_eq!(ids.len(), choices.len(), "{view:?}: имена повторяются");
        for choice in choices {
            assert!(!choice.changes.is_empty(), "{view:?}/{}", choice.id);
        }
    }
}

/// Иначе выбрать прежнее значение было бы нельзя: одно значение меняло бы то,
/// чего не трогает другое.
#[test]
fn the_choices_of_one_setting_change_the_same_things() {
    for view in View::ALL {
        let subjects = |index: usize| -> Vec<String> {
            view.choices()[index].changes.iter().map(subject).collect()
        };
        for index in 1..view.choices().len() {
            assert_eq!(subjects(index), subjects(0), "{view:?}");
        }
    }
}

#[test]
fn two_settings_never_fight_over_one_thing() {
    let mut owners = HashSet::new();
    for view in View::ALL {
        for change in view.choices()[0].changes {
            let is_new = owners.insert(subject(change));
            assert!(is_new, "{view:?}: {change:?} меняет и другая настройка");
        }
    }
}

/// Иначе REAPER не скажет, какое из действий было выбрано прежде, и вернуть
/// его будет нельзя.
#[test]
fn an_exclusive_action_belongs_to_its_group() {
    for view in View::ALL {
        for choice in view.choices() {
            for change in choice.changes {
                if let Change::Pick(action, among) = change {
                    assert!(among.contains(action), "{view:?}/{}", choice.id);
                }
            }
        }
    }
}

#[test]
fn a_grid_that_follows_the_zoom_is_a_fine_grid_with_sparse_lines() {
    let mut project = Project::starter();
    project
        .reaper
        .insert(View::GridDensity, "adaptive".to_owned());
    let changes = project.view_changes();
    // Деление 1/64, а линии и привязка — не чаще, чем через 20 пикселей.
    let expected = [
        Change::Variable("projgriddiv", "0.0625"),
        Change::Variable("projgridmin", "20"),
        Change::Variable("projgridsnapmin", "20"),
    ];
    assert_eq!(changes, expected);
}

#[test]
fn the_transport_goes_to_the_bottom_of_the_window() {
    let mut project = Project::starter();
    assert_eq!(project.view(View::TransportPlace).id, "below");
    project
        .reaper
        .insert(View::TransportPlace, "bottom".to_owned());
    let [Change::Pick(action, among)] = project.view_changes()[..] else {
        panic!("ждём одно действие из группы");
    };
    assert_eq!(action, 41605);
    assert!(among.contains(&41603), "в группе нет места по умолчанию");
}

#[test]
fn a_theme_that_chose_nothing_leaves_reaper_alone() {
    let project = Project::starter();
    assert!(project.reaper.is_empty());
    assert!(project.view_changes().is_empty());
    assert!(!project.to_json().contains("\"reaper\""));
    // На макете при этом — то, что в REAPER по умолчанию.
    assert_eq!(project.view(View::GridOrder).id, "over");
    assert_eq!(project.view(View::ClipName).id, "above");
}

#[test]
fn the_choices_are_kept_in_the_project_file() {
    let project = chosen();
    assert_eq!(project.view(View::GridOrder).id, "under");
    assert_eq!(project.view(View::ClipName).id, "inside");
    assert_eq!(project.view(View::ClipButtons).id, "shown");
    let again = Project::from_json(&project.to_json()).unwrap();
    assert_eq!(again.reaper, project.reaper);
}

#[test]
fn only_the_chosen_settings_reach_reaper() {
    let changes = chosen().view_changes();
    assert!(
        changes.contains(&Change::Variable("gridinbg", "2")),
        "{changes:?}"
    );
    // Название внутри клипа: названия показаны и стоят не над клипом.
    assert!(
        changes.contains(&Change::Toggle(40651, true)),
        "{changes:?}"
    );
    assert!(
        changes.contains(&Change::Toggle(40258, false)),
        "{changes:?}"
    );
    let touches_buttons = |change: &Change| matches!(change, Change::Variable("itemicons", _));
    assert!(!changes.iter().any(touches_buttons), "{changes:?}");
}

#[test]
fn an_unknown_value_is_reported_and_does_not_reach_reaper() {
    let mut project = chosen();
    project
        .reaper
        .insert(View::GridOrder, "sideways".to_owned());
    let problems = project.problems();
    let faults: Vec<&Fault> = problems.iter().map(|problem| &problem.fault).collect();
    assert_eq!(faults, [&Fault::UnknownViewChoice("sideways".to_owned())]);
    assert_eq!(problems[0].subject, "grid-order");
    let touches_grid = |change: &Change| matches!(change, Change::Variable("gridinbg", _));
    assert!(!project.view_changes().iter().any(touches_grid));
    assert_eq!(project.view(View::GridOrder).id, "over");
}

#[test]
fn an_unknown_setting_does_not_load() {
    let text = CHOSEN.replace("grid-order", "grid-colour");
    assert!(Project::from_json(&text).is_err());
}
