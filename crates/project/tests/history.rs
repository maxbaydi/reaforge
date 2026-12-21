//! Отмена и повтор.

use project::{History, Project};

fn named(name: &str) -> Project {
    Project {
        name: name.into(),
        ..Project::default()
    }
}

fn rename(history: &mut History, action: &str, name: &str) {
    history.edit(action, |project| project.name = name.into());
}

#[test]
fn undo_and_redo_walk_through_the_steps() {
    let mut history = History::new(named("а"));
    assert!(!history.can_undo() && !history.can_redo());
    rename(&mut history, "имя 1", "б");
    rename(&mut history, "имя 2", "в");
    assert!(history.undo());
    assert_eq!(history.project().name, "б");
    assert!(history.undo() && !history.undo());
    assert_eq!(history.project().name, "а");
    assert!(history.redo() && history.redo() && !history.redo());
    assert_eq!(history.project().name, "в");
}

#[test]
fn a_new_edit_drops_the_redo_steps() {
    let mut history = History::new(named("а"));
    rename(&mut history, "имя 1", "б");
    history.undo();
    rename(&mut history, "имя 2", "в");
    assert!(!history.can_redo());
    history.undo();
    assert_eq!(history.project().name, "а");
}

#[test]
fn a_drag_is_one_step() {
    let mut history = History::new(named("а"));
    for name in ["б", "в", "г"] {
        rename(&mut history, "перетаскивание", name);
    }
    history.finish();
    // То же действие после отпускания мыши — уже новый шаг.
    rename(&mut history, "перетаскивание", "д");
    history.undo();
    assert_eq!(history.project().name, "г");
    history.undo();
    assert_eq!(history.project().name, "а");
}

#[test]
fn undo_ends_the_drag() {
    let mut history = History::new(named("а"));
    rename(&mut history, "перетаскивание", "б");
    history.undo();
    rename(&mut history, "перетаскивание", "в");
    history.undo();
    assert_eq!(history.project().name, "а");
}

#[test]
fn an_edit_without_changes_is_not_a_step() {
    let mut history = History::new(named("а"));
    rename(&mut history, "имя", "а");
    assert!(!history.can_undo());
    // Перетаскивание, вернувшееся на место, тоже отменять незачем.
    rename(&mut history, "перетаскивание", "б");
    rename(&mut history, "перетаскивание", "а");
    history.finish();
    assert!(!history.can_undo());
}

#[test]
fn unsaved_changes_are_known() {
    let mut history = History::new(named("а"));
    assert!(!history.is_modified());
    rename(&mut history, "имя", "б");
    assert!(history.is_modified());
    history.mark_saved();
    assert!(!history.is_modified());
    history.undo();
    assert!(history.is_modified());
    history.redo();
    assert!(!history.is_modified(), "вернулись к сохранённому");
}

#[test]
fn old_steps_are_forgotten() {
    let mut history = History::new(named("старт"));
    for index in 0..History::LIMIT + 50 {
        rename(&mut history, &index.to_string(), &index.to_string());
    }
    let mut steps = 0;
    while history.undo() {
        steps += 1;
    }
    assert_eq!(steps, History::LIMIT);
    assert_eq!(history.project().name, "49");
}
