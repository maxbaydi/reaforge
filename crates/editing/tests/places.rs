//! Места элементов: перетаскивание, края, прилипание, выравнивание, привязки.

mod common;

use catalog::{Flag, Operator, Panel, Property};
use common::*;
use editing::{Edge, Grip, Hold, Line, Side, Target, View};
use project::{Condition, Flow, Project, Value};
use walter::Area;

#[test]
fn drag_changes_the_value_that_is_in_force() {
    let mut project = project();
    let (tall, low) = (view(72.0), view(30.0));
    edit(&mut project, |design| {
        editing::shift(design, &ids(&["mute", "solo"]), &tall, 10.0, -2.0)
    });
    assert_eq!(place(&project, &tall, "mute"), [210.0, 2.0, 20.0, 20.0]);
    assert_eq!(place(&project, &tall, "solo"), [234.0, 8.0, 20.0, 20.0]);
    // На низкой панели `x` задаёт правило: сдвигается оно, а не основа.
    edit(&mut project, |design| {
        editing::shift(design, &ids(&["mute"]), &low, 5.0, 0.0)
    });
    assert_eq!(place(&project, &low, "mute")[0], 185.0);
    assert_eq!(place(&project, &tall, "mute")[0], 210.0);
}

#[test]
fn layout_keeps_its_own_changes() {
    let mut project = project();
    let narrow = View {
        layout: Some("Узкий".into()),
        ..view(72.0)
    };
    for _ in 0..2 {
        edit(&mut project, |design| {
            editing::shift(design, &ids(&["solo"]), &narrow, -20.0, 0.0)
        });
    }
    assert_eq!(place(&project, &narrow, "solo")[0], 184.0);
    assert_eq!(
        place(&project, &view(72.0), "solo")[0],
        224.0,
        "основной вид не тронут"
    );
    let solo = &project.panels[&Panel::Track].elements[1];
    assert_eq!(
        solo.style.rules.len(),
        1,
        "у макета одно правило: {:?}",
        solo.style.rules
    );
}

#[test]
fn chosen_rule_receives_the_change() {
    let mut project = project();
    let view = view(72.0);
    edit(&mut project, |design| {
        let style = editing::style_mut(design, "mute").unwrap();
        let when = vec![Condition::Flag(Flag::Selected, true)];
        let rule = editing::add_rule(style, when);
        editing::write(
            style,
            &view,
            Target::Rule(rule),
            Property::Y,
            Value::Number(30.0),
        );
        assert_eq!(
            editing::read(style, &view, Property::Y),
            Some(Value::Number(4.0))
        );
    });
    let selected = View {
        flags: [Flag::Selected].into(),
        ..view.clone()
    };
    assert_eq!(place(&project, &selected, "mute")[1], 30.0);
    assert_eq!(place(&project, &view, "mute")[1], 4.0);
}

#[test]
fn resize_moves_only_the_dragged_side() {
    let mut project = project();
    let view = view(72.0);
    let top_left = Grip {
        x: Side::Start,
        y: Side::Start,
    };
    edit(&mut project, |design| {
        editing::resize(design, "solo", top_left, &view, 6.0, -4.0)
    });
    assert_eq!(place(&project, &view, "solo"), [230.0, 6.0, 14.0, 24.0]);
    // Меньше точки элемент не станет, а другой край не сдвинется.
    edit(&mut project, |design| {
        editing::resize(design, "solo", top_left, &view, 500.0, 0.0)
    });
    assert_eq!(place(&project, &view, "solo"), [243.0, 6.0, 1.0, 24.0]);
    // Внутри группы место выделяет она, поэтому меняется только размер.
    let right = Grip {
        x: Side::End,
        y: Side::Middle,
    };
    edit(&mut project, |design| {
        editing::resize(design, "recarm", right, &view, 8.0, 9.0)
    });
    assert_eq!(place(&project, &view, "recarm")[2..], [28.0, 20.0]);
    let free = editing::resizable(&project.panels[&Panel::Track], "label", &view);
    assert_eq!(free, (false, true), "ширину названия задаёт группа");
}

#[test]
fn edges_stick_to_neighbours_and_the_panel() {
    let area = |left, top, right, bottom| Area {
        left,
        top,
        right,
        bottom,
    };
    let others = [area(100.0, 10.0, 140.0, 30.0)];
    let moving = area(57.0, 13.0, 97.0, 33.0);
    let snapped = editing::snap(moving, Grip::MOVE, &others, (300.0, 72.0), 4.0);
    // Правый край — к левому краю соседа, верх — к верху.
    assert_eq!((snapped.dx, snapped.dy), (3.0, -3.0));
    assert!(snapped.lines.contains(&Line {
        edge: Edge::Left,
        at: 100.0,
        from: 10.0,
        to: 30.0
    }));
    let far = editing::snap(
        area(50.0, 40.0, 60.0, 50.0),
        Grip::MOVE,
        &others,
        (300.0, 200.0),
        4.0,
    );
    assert_eq!((far.dx, far.dy, far.lines.len()), (0.0, 0.0, 0));
    // При изменении размера прилипает только тот край, который тянут.
    let right = Grip {
        x: Side::End,
        y: Side::Middle,
    };
    let resized = editing::snap(
        area(250.0, 0.0, 298.0, 20.0),
        right,
        &[],
        (300.0, 72.0),
        4.0,
    );
    assert_eq!((resized.dx, resized.dy), (2.0, 0.0));
}

#[test]
fn alignment_and_even_gaps() {
    let mut project = project();
    let view = view(72.0);
    let three = ids(&["mute", "solo", "fx"]);
    let before = areas(&project, &view);
    edit(&mut project, |design| {
        editing::align(design, &three, &before, &view, Edge::Top)
    });
    for id in &three {
        assert_eq!(place(&project, &view, id)[1], 4.0);
    }
    edit(&mut project, |design| {
        editing::distribute(design, &three, &before, &view, Flow::Row)
    });
    // Крайние на месте, между соседями поровну: 200…220, 230…250, 260…284.
    assert_eq!(place(&project, &view, "solo")[0], 230.0);
}

#[test]
fn value_can_be_taken_back() {
    let mut project = project();
    let view = view(72.0);
    let height = |project: &Project| {
        let style = editing::style(&project.panels[&Panel::Track], "mute").unwrap();
        editing::read(style, &view, Property::Height)
    };
    let mut rule = 0;
    edit(&mut project, |design| {
        let style = editing::style_mut(design, "mute").unwrap();
        rule = editing::add_rule(style, vec![Condition::Height(Operator::Greater, 60.0)]);
        let big = Value::Number(30.0);
        editing::write(style, &view, Target::Rule(rule), Property::Height, big);
    });
    assert_eq!(height(&project), Some(Value::Number(30.0)));
    edit(&mut project, |design| {
        let style = editing::style_mut(design, "mute").unwrap();
        editing::clear(style, &view, Target::Visible, Property::Height);
        assert!(style.rules[rule].set.is_empty(), "само правило остаётся");
    });
    assert_eq!(
        height(&project),
        Some(Value::Number(20.0)),
        "вернулась основа"
    );
}

#[test]
fn attaching_to_another_side_keeps_the_place() {
    let mut project = project();
    // Панель шире, чем в проекте: привязка уже сдвинула или растянула элемент.
    let mut view = view(72.0);
    view.width += 10.0;
    for (id, holds) in [
        ("mute", [Hold::Start, Hold::Both, Hold::Middle, Hold::End]),
        ("fx", [Hold::Both, Hold::End, Hold::Start, Hold::Both]),
    ] {
        let before = place(&project, &view, id);
        for hold in holds {
            let area = areas(&project, &view).get(id).unwrap();
            edit(&mut project, |design| {
                editing::attach(design, id, area, &view, Flow::Row, hold);
                assert_eq!(editing::hold(design, id, &view, Flow::Row), Some(hold));
            });
            assert_eq!(place(&project, &view, id), before, "{id} {hold:?}");
        }
    }
}
