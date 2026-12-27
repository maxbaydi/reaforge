//! Состав панели: группы, добавление, удаление, слои, макеты, копии.

mod common;

use std::collections::BTreeMap;

use catalog::{Panel, Property};
use common::*;
use editing::{Areas, Layer, New, View};
use preview::Board;
use project::{Design, Flow, Project, Scale, Value};
use walter::Area;

fn number(design: &Design, id: &str, property: Property) -> Option<Value> {
    let element = design.elements.iter().find(|element| element.id == id)?;
    element.style.props.get(&property).copied()
}

#[test]
fn grouping_keeps_places_and_order() {
    let mut project = project();
    let view = view(72.0);
    let before = areas(&project, &view);
    let mut group = String::new();
    edit(&mut project, |design| {
        group = editing::group(design, &ids(&["fx", "mute", "solo"]), &before, Flow::Row).unwrap();
    });
    assert_eq!(project.problems(), []);
    let design = &project.panels[&Panel::Track];
    let row = design
        .groups
        .iter()
        .find(|known| known.id == group)
        .unwrap();
    assert_eq!(row.items, ["mute", "solo", "fx"]);
    assert_eq!(place(&project, &view, "mute")[..2], [200.0, 4.0]);
    assert_eq!(place(&project, &view, "solo")[0], 224.0);

    let grouped = areas(&project, &view);
    edit(&mut project, |design| {
        editing::ungroup(design, &group, &grouped, &view)
    });
    for id in ["mute", "solo", "fx"] {
        assert_eq!(areas(&project, &view).get(id), grouped.get(id), "{id}");
    }
    assert_eq!(project.panels[&Panel::Track].groups.len(), 1);
}

#[test]
fn item_can_join_leave_and_change_its_place_in_a_group() {
    let mut project = project();
    let view = view(72.0);
    let before = areas(&project, &view);
    let design = |project: &Project| project.panels[&Panel::Track].clone();
    // Точка между записью и громкостью.
    let spot = editing::drop_spot(&design(&project), &before, (119.0, 50.0), &ids(&["mute"]));
    assert_eq!(spot, Some(("Ряд".to_owned(), 2)));
    assert_eq!(
        editing::drop_spot(&design(&project), &before, (250.0, 50.0), &ids(&["mute"])),
        None
    );
    edit(&mut project, |design| {
        editing::put(design, &ids(&["mute"]), "Ряд", 2)
    });
    assert_eq!(
        design(&project).groups[0].items,
        ["label", "recarm", "mute", "volume"]
    );
    edit(&mut project, |design| {
        editing::put(design, &ids(&["mute"]), "Ряд", 0)
    });
    assert_eq!(
        design(&project).groups[0].items,
        ["mute", "label", "recarm", "volume"]
    );
    assert_eq!(
        place(&project, &view, "mute")[..2],
        [0.0, 40.0],
        "своё место уступило группе"
    );
    let place_before = areas(&project, &view).get("mute").unwrap();
    edit(&mut project, |design| {
        editing::take_out(design, "mute", place_before, &view)
    });
    assert_eq!(areas(&project, &view).get("mute"), Some(place_before));
    assert_eq!(
        design(&project).groups[0].items,
        ["label", "recarm", "volume"]
    );
}

#[test]
fn released_items_leave_their_rows_and_stay_where_they_were() {
    let mut project = project();
    let view = view(72.0);
    let before = areas(&project, &view);
    // Надпись стоит в ряду, мьют свободен.
    edit(&mut project, |design| {
        editing::release(design, &ids(&["mute", "label"]), &before, &view)
    });
    let design = &project.panels[&Panel::Track];
    assert!(editing::parent(design, "label").is_none());
    assert_eq!(design.groups[0].items, ["recarm", "volume"]);
    let after = areas(&project, &view);
    assert_eq!(after.get("label"), before.get("label"));
    assert_eq!(after.get("mute"), before.get("mute"));
    // Свободному элементу выходить неоткуда.
    let once = project.clone();
    edit(&mut project, |design| {
        editing::release(design, &ids(&["mute", "label"]), &after, &view)
    });
    assert_eq!(project, once);
}

#[test]
fn several_items_keep_together_in_a_group() {
    let mut project = project();
    let moving = ids(&["label", "recarm"]);
    edit(&mut project, |design| {
        editing::put(design, &ids(&["mute", "solo"]), "Ряд", 3);
        // Место считается среди тех, кто остаётся: громкость, мьют, соло.
        editing::put(design, &moving, "Ряд", 1);
    });
    let items = |project: &Project| project.panels[&Panel::Track].groups[0].items.clone();
    assert_eq!(
        items(&project),
        ["volume", "label", "recarm", "mute", "solo"]
    );
    edit(&mut project, |design| {
        editing::put(design, &moving, "Ряд", 3)
    });
    assert_eq!(
        items(&project),
        ["volume", "mute", "solo", "label", "recarm"]
    );
    // Группа в себя не ложится и соседей за собой не теряет.
    edit(&mut project, |design| {
        editing::put(design, &ids(&["Ряд"]), "Ряд", 0)
    });
    assert_eq!(items(&project).len(), 5);
    assert_eq!(project.problems(), []);
}

#[test]
fn the_edge_of_a_row_means_beside_it() {
    let mut project = project();
    let view = view(72.0);
    let mut wrap = |items: &[&str], flow| {
        let places = areas(&project, &view);
        let mut group = None;
        edit(&mut project, |design| {
            group = editing::group(design, &ids(items), &places, flow);
        });
        group.unwrap()
    };
    let upper = wrap(&["mute", "solo"], Flow::Row);
    let column = wrap(&[&upper, "Ряд"], Flow::Column);
    let after = areas(&project, &view);
    let row = after.get("Ряд").unwrap();
    let design = &project.panels[&Panel::Track];
    let spot = |y: f32, moving: &str| {
        editing::drop_spot(design, &after, (row.left + 100.0, y), &ids(&[moving])).unwrap()
    };
    let middle = (row.top + row.bottom) / 2.0;
    assert_eq!(spot(middle, "fx").0, "Ряд");
    assert_eq!(spot(row.top + 1.0, "fx"), (column.clone(), 1));
    assert_eq!(spot(row.bottom - 1.0, "fx"), (column, 2));
    // Своя группа держит элемент до самого края: порядок в ней меняют чаще.
    assert_eq!(spot(row.top + 1.0, "label").0, "Ряд");
}

#[test]
fn new_elements_appear_on_top_where_they_were_dropped() {
    let mut project = project();
    let view = view(72.0);
    let known = |project: &Project| -> Vec<&'static str> {
        let design = &project.panels[&Panel::Track];
        editing::available(design, Panel::Track)
            .map(|element| element.id)
            .collect()
    };
    assert!(known(&project).contains(&"pan") && !known(&project).contains(&"mute"));
    let mut own = Vec::new();
    edit(&mut project, |design| {
        editing::add(design, Panel::Track, New::Known("pan"), Some((100.0, 20.0)));
        own = vec![
            editing::add(design, Panel::Track, New::Text, None),
            editing::add(design, Panel::Track, New::Text, None),
            editing::add(design, Panel::Track, New::Button, None),
        ];
    });
    assert_eq!(own, ["custom.text1", "custom.text2", "custom.button1"]);
    assert_eq!(project.problems(), []);
    assert!(!known(&project).contains(&"pan"));
    let [x, y, width, height] = place(&project, &view, "pan");
    assert_eq!((x + width / 2.0, y + height / 2.0), (100.0, 20.0));
    // Фон ложится под всё, что уже есть.
    let mut fill = String::new();
    edit(&mut project, |design| {
        fill = editing::add(design, Panel::Track, New::Fill, None)
    });
    assert_eq!(
        project.panels[&Panel::Track].elements.last().unwrap().id,
        fill
    );
    assert_eq!(place(&project, &view, &fill), [0.0, 0.0, 300.0, 72.0]);
}

#[test]
fn removal_cleans_up_after_itself() {
    let mut project = project();
    edit(&mut project, |design| {
        editing::remove(design, &ids(&["recarm"]))
    });
    assert_eq!(
        project.panels[&Panel::Track].groups[0].items,
        ["label", "volume"]
    );
    edit(&mut project, |design| {
        editing::remove(design, &ids(&["Ряд", "mute"]))
    });
    let design = &project.panels[&Panel::Track];
    let left: Vec<&str> = design
        .elements
        .iter()
        .map(|element| element.id.as_str())
        .collect();
    assert_eq!((left, design.groups.len()), (vec!["solo", "fx"], 0));
    assert_eq!(project.problems(), []);
}

#[test]
fn layers_and_layouts() {
    let mut project = project();
    let order = |project: &Project| -> Vec<String> {
        let elements = project.panels[&Panel::Track].elements.iter();
        elements.map(|element| element.id.clone()).collect()
    };
    edit(&mut project, |design| {
        editing::raise(design, "fx", Layer::Up)
    });
    assert_eq!(order(&project)[..3], ["mute", "fx", "solo"]);
    edit(&mut project, |design| {
        editing::raise(design, "fx", Layer::Bottom)
    });
    assert_eq!(order(&project).last().unwrap(), "fx");
    edit(&mut project, |design| {
        editing::write_visible(
            design,
            "fx",
            &View {
                layout: Some("Узкий".into()),
                ..view(72.0)
            },
            BTreeMap::from([(Property::Visible, Value::Flag(false))]),
        );
        editing::rename_layout(design, "Узкий", "Тонкий");
    });
    let thin = View {
        layout: Some("Тонкий".into()),
        ..view(72.0)
    };
    assert_eq!(areas(&project, &thin).get("fx"), None);
    edit(&mut project, |design| {
        editing::remove_layout(design, "Тонкий")
    });
    let design = &project.panels[&Panel::Track];
    assert!(
        design.layouts.is_empty()
            && design
                .elements
                .iter()
                .all(|e| e.id != "fx" || e.style.rules.is_empty())
    );
    assert_eq!(
        number(design, "fx", Property::X),
        Some(Value::Number(260.0))
    );
}

#[test]
fn every_element_can_be_added_and_is_ready_to_use() {
    for panel in Panel::ALL {
        let mut project = project();
        let design = project.panels.entry(panel).or_default();
        design.elements.clear();
        design.groups.clear();
        for known in catalog::elements(panel) {
            editing::add(design, panel, New::Known(known.id), None);
        }
        assert_eq!(editing::available(design, panel).count(), 0);
        assert_eq!(project.problems(), [], "{panel:?}");
        assert!(Board::new(&project, panel, None, Scale::Normal).is_ok());
    }
}

#[test]
fn own_element_can_be_copied() {
    let mut project = project();
    edit(&mut project, |design| {
        let first = editing::add(design, Panel::Track, New::Button, Some((50.0, 50.0)));
        assert_eq!(
            editing::duplicate(design, &first).as_deref(),
            Some("custom.button2")
        );
        assert_eq!(
            editing::duplicate(design, "mute"),
            None,
            "элемент REAPER один"
        );
    });
    let view = view(72.0);
    let [x, y, ..] = place(&project, &view, "custom.button2");
    assert_eq!((x, y), (48.0, 48.0));
}

#[test]
fn group_can_be_renamed() {
    let mut project = project();
    let before = place(&project, &view(72.0), "label");
    edit(&mut project, |design| {
        assert!(
            !editing::rename_group(design, "Ряд", "mute"),
            "имя элемента занято"
        );
        assert!(!editing::rename_group(design, "Ряд", " "));
        assert!(editing::rename_group(design, "Ряд", " Шапка "));
        assert_eq!(editing::parent(design, "label").unwrap().id, "Шапка");
    });
    assert_eq!(place(&project, &view(72.0), "label"), before);
}

#[test]
fn renamed_group_stays_in_its_parent() {
    let mut project = project();
    edit(&mut project, |design| {
        let places = [("Ряд", 0.0), ("fx", 60.0)].map(|(id, top)| {
            let area = Area {
                left: 0.0,
                top,
                right: 20.0,
                bottom: top + 20.0,
            };
            (id.to_owned(), area)
        });
        let areas = Areas::new(&Design::default(), places);
        let outer = editing::group(design, &ids(&["Ряд", "fx"]), &areas, Flow::Column).unwrap();
        assert!(editing::rename_group(design, "Ряд", "Шапка"));
        assert_eq!(editing::parent(design, "Шапка").unwrap().id, outer);
    });
    assert_eq!(project.problems(), []);
}

fn hide(project: &mut Project, id: &str) {
    edit(project, |design| {
        let mut elements = design.elements.iter_mut();
        let element = elements.find(|element| element.id == id).unwrap();
        let hidden = Value::Flag(false);
        element.style.props.insert(Property::Visible, hidden);
    });
}

#[test]
fn hidden_items_join_a_group_next_to_their_neighbours() {
    let mut project = project();
    let view = view(72.0);
    // У скрытых элементов места на панели нет: запись лежит в ряду, эффекты — нет.
    hide(&mut project, "recarm");
    hide(&mut project, "fx");
    let before = areas(&project, &view);
    assert!(before.get("recarm").is_none() && before.get("fx").is_none());
    let (mut inner, mut outer) = (String::new(), String::new());
    edit(&mut project, |design| {
        let row = Flow::Row;
        inner = editing::group(design, &ids(&["volume", "recarm"]), &before, row).unwrap();
        outer = editing::group(design, &ids(&["fx", "mute"]), &before, row).unwrap();
        // Одних скрытых мало: такой группе негде встать.
        assert_eq!(editing::group(design, &ids(&["fx"]), &before, row), None);
    });
    assert_eq!(project.problems(), []);
    let design = &project.panels[&Panel::Track];
    let items = |id: &str| {
        let group = design.groups.iter().find(|known| known.id == id).unwrap();
        group.items.clone()
    };
    // Скрытый остаётся перед тем, перед кем стоял, или после того, за кем шёл.
    assert_eq!(items(&inner), ["recarm", "volume"]);
    assert_eq!(items("Ряд"), ["label", inner.as_str()]);
    assert_eq!(items(&outer), ["mute", "fx"]);
    // Те, кого видно, с места не сдвинулись.
    let after = areas(&project, &view);
    for id in ["volume", "mute"] {
        assert_eq!(after.get(id), before.get(id), "{id}");
    }
}

#[test]
fn items_of_a_hidden_row_can_be_grouped_inside_it() {
    let mut project = project();
    let view = view(72.0);
    // Внутри ряда место считает сам ряд, поэтому хватает и одних скрытых.
    hide(&mut project, "recarm");
    hide(&mut project, "volume");
    let before = areas(&project, &view);
    let mut inner = None;
    edit(&mut project, |design| {
        inner = editing::group(design, &ids(&["recarm", "volume"]), &before, Flow::Row);
    });
    let inner = inner.expect("скрытые собраны");
    assert_eq!(project.problems(), []);
    let design = &project.panels[&Panel::Track];
    let row = design
        .groups
        .iter()
        .find(|known| known.id == "Ряд")
        .unwrap();
    assert_eq!(row.items, ["label", inner.as_str()]);

    // На самой панели такой группе по-прежнему негде встать.
    hide(&mut project, "mute");
    hide(&mut project, "solo");
    let hidden = areas(&project, &view);
    let mut made = None;
    edit(&mut project, |design| {
        made = editing::group(design, &ids(&["mute", "solo"]), &hidden, Flow::Row);
    });
    assert_eq!(made, None);
}
