//! Ряды и колонки: место, свободное пространство, скрытые элементы.

use crate::common::{View, track_project};
use project::{Project, Scale};
use serde_json::{Value, json};

/// Три кнопки 20×10 в ряду от x=10 шириной 100, с промежутком 5.
fn row(group: Value, items: [Value; 3]) -> Project {
    let mut props = json!({"x": 10, "y": 4, "width": 100, "height": 30, "gap": 5});
    merge(&mut props, &group["props"]);
    let elements: Vec<Value> = ["mute", "solo", "fx"]
        .iter()
        .zip(&items)
        .map(|(id, item)| {
            let mut props = json!({"width": 20, "height": 10});
            merge(&mut props, &item["props"]);
            json!({"id": id, "props": props, "rules": item.get("rules").unwrap_or(&json!([]))})
        })
        .collect();
    track_project(json!({
        "props": {"width": 200, "height": 60},
        "elements": elements,
        "groups": [{
            "id": "buttons",
            "flow": group.get("flow").unwrap_or(&json!("row")),
            "items": ["mute", "solo", "fx"],
            "props": props,
            "rules": group.get("rules").unwrap_or(&json!([])),
        }],
    }))
}

fn merge(target: &mut Value, extra: &Value) {
    for (key, value) in extra.as_object().into_iter().flatten() {
        target[key] = value.clone();
    }
}

/// Левый и правый край каждой кнопки.
fn columns(view: &View) -> Vec<Option<[f32; 2]>> {
    let sides = |id| view.area(id).map(|[left, _, right, _]| [left, right]);
    ["mute", "solo", "fx"].map(sides).to_vec()
}

fn plain() -> [Value; 3] {
    [json!({}), json!({}), json!({})]
}

#[test]
fn items_follow_each_other() {
    let view = View::new(&row(json!({}), plain()), (200.0, 60.0));
    assert_eq!(
        columns(&view),
        [Some([10.0, 30.0]), Some([35.0, 55.0]), Some([60.0, 80.0])]
    );
    assert_eq!(view.area("mute"), Some([10.0, 4.0, 30.0, 14.0]));
}

#[test]
fn a_hidden_item_gives_its_place_to_neighbours() {
    let hides = json!({"rules": [{"when": [{"height": ["<", 40]}], "set": {"visible": false}}]});
    let project = row(json!({}), [json!({}), hides, json!({})]);
    let low = View::new(&project, (200.0, 30.0));
    assert_eq!(
        columns(&low),
        [Some([10.0, 30.0]), None, Some([35.0, 55.0])]
    );
    let high = View::new(&project, (200.0, 60.0));
    assert_eq!(columns(&high)[2], Some([60.0, 80.0]));
}

#[test]
fn a_row_can_be_centered_or_pushed_to_the_end() {
    let aligned = |align: f32| {
        let project = row(
            json!({"props": {"align": align, "anchor-right": 1}}),
            plain(),
        );
        columns(&View::new(&project, (240.0, 60.0)))
    };
    // Занято 70 из 100; панель шире базовой на 40.
    assert_eq!(aligned(0.0)[0], Some([10.0, 30.0]));
    assert_eq!(aligned(0.5)[0], Some([45.0, 65.0]));
    assert_eq!(aligned(1.0)[2], Some([130.0, 150.0]));
}

#[test]
fn growing_items_share_the_free_space() {
    let grow = |weight: f32| json!({"props": {"grow": weight}});
    let project = row(
        json!({"props": {"anchor-right": 1}}),
        [grow(1.0), json!({}), grow(2.0)],
    );
    // Свободно 30: 10 и 20.
    assert_eq!(
        columns(&View::new(&project, (200.0, 60.0))),
        [Some([10.0, 40.0]), Some([45.0, 65.0]), Some([70.0, 110.0])]
    );
    // Прирост панели делится так же и концы ряда стоят у своих краёв.
    assert_eq!(
        columns(&View::new(&project, (230.0, 60.0))),
        [Some([10.0, 50.0]), Some([55.0, 75.0]), Some([80.0, 140.0])]
    );
}

#[test]
fn space_of_a_hidden_growing_item_goes_to_the_others() {
    let hidden = json!({"props": {"grow": 1, "visible": false}});
    let project = row(
        json!({}),
        [hidden, json!({}), json!({"props": {"grow": 1}})],
    );
    assert_eq!(
        columns(&View::new(&project, (200.0, 60.0))),
        [None, Some([10.0, 30.0]), Some([35.0, 110.0])]
    );
}

#[test]
fn items_align_across_the_group() {
    let project = row(
        json!({"props": {"cross-align": 0.5, "anchor-bottom": 1}}),
        [
            json!({}),
            json!({"props": {"stretch": true}}),
            json!({"props": {"y": 2, "x": 1}}),
        ],
    );
    let view = View::new(&project, (200.0, 80.0));
    // Высота группы 30 + 20 прироста.
    assert_eq!(view.area("mute"), Some([10.0, 24.0, 30.0, 34.0]));
    assert_eq!(view.area("solo"), Some([35.0, 4.0, 55.0, 54.0]));
    assert_eq!(
        view.area("fx"),
        Some([61.0, 26.0, 81.0, 36.0]),
        "свой сдвиг"
    );
}

#[test]
fn a_column_goes_down() {
    let project = row(
        json!({"flow": "column", "props": {"height": 50, "gap": 2, "cross-align": 1}}),
        plain(),
    );
    let view = View::new(&project, (200.0, 60.0));
    assert_eq!(view.area("mute"), Some([90.0, 4.0, 110.0, 14.0]));
    assert_eq!(view.area("solo"), Some([90.0, 16.0, 110.0, 26.0]));
    assert_eq!(view.area("fx"), Some([90.0, 28.0, 110.0, 38.0]));
}

#[test]
fn a_hidden_group_hides_everything_inside() {
    let rules = json!([{"when": [{"width": ["<", 150]}], "set": {"visible": false}}]);
    let project = row(json!({"rules": rules}), plain());
    assert_eq!(
        columns(&View::new(&project, (140.0, 60.0))),
        [None, None, None]
    );
    assert!(View::new(&project, (200.0, 60.0)).area("fx").is_some());
}

fn nested() -> Project {
    track_project(json!({
        "props": {"width": 200, "height": 60},
        "elements": [
            {"id": "label", "props": {"width": 40, "height": 20, "grow": 1}},
            {"id": "mute", "props": {"width": 20, "height": 20}},
            {"id": "volume", "props": {"width": 40, "height": 20, "grow": 1}},
            {"id": "pan", "props": {"width": 20, "height": 20}},
        ],
        "groups": [
            {"id": "lower", "flow": "row", "items": ["volume", "pan"],
             "props": {"height": 20, "stretch": true},
             "rules": [{"when": [{"height": ["<", 50]}], "set": {"visible": false}}]},
            {"id": "upper", "flow": "row", "items": ["label", "mute"],
             "props": {"height": 20, "stretch": true}},
            {"id": "all", "flow": "column", "items": ["upper", "lower"],
             "props": {"x": 10, "y": 5, "width": 180, "height": 50, "gap": 10, "align": 0.5,
                       "anchor-right": 1, "anchor-bottom": 1}},
        ],
    }))
}

#[test]
fn groups_nest() {
    let view = View::new(&nested(), (260.0, 60.0));
    assert_eq!(view.area("label"), Some([10.0, 5.0, 230.0, 25.0]));
    assert_eq!(view.area("mute"), Some([230.0, 5.0, 250.0, 25.0]));
    assert_eq!(view.area("volume"), Some([10.0, 35.0, 230.0, 55.0]));
    // Скрытый ряд отдаёт место: верхний встаёт по центру колонки.
    let low = View::new(&nested(), (200.0, 40.0));
    assert_eq!(low.area("volume"), None);
    assert_eq!(low.area("label"), Some([10.0, 10.0, 170.0, 30.0]));
}

/// Ряд из вложенной группы без своего размера и кнопки за ней.
fn by_content(inner: Value) -> Project {
    let hides =
        |limit: u32| json!([{"when": [{"height": ["<", limit]}], "set": {"visible": false}}]);
    let mut group = json!({"id": "inner", "flow": "row", "items": ["mute", "solo"],
                           "props": {"gap": 2}});
    merge(&mut group["props"], &inner);
    track_project(json!({
        "props": {"width": 200, "height": 60},
        "elements": [
            {"id": "mute", "props": {"width": 20, "height": 10}, "rules": hides(50)},
            {"id": "solo", "props": {"width": 30, "height": 16}, "rules": hides(30)},
            {"id": "fx", "props": {"width": 20, "height": 10}},
        ],
        "groups": [
            {"id": "outer", "flow": "row", "items": ["inner", "fx"], "props": {"x": 10, "gap": 5}},
            group,
        ],
    }))
}

#[test]
fn a_group_without_a_size_fits_its_content() {
    let project = by_content(json!({}));
    let at = |height, id| View::new(&project, (200.0, height)).area(id);
    assert_eq!(at(60.0, "solo"), Some([32.0, 0.0, 62.0, 16.0]));
    assert_eq!(at(60.0, "fx"), Some([67.0, 0.0, 87.0, 10.0]));
    // Скрытая кнопка сжимает группу, и сосед подвигается.
    assert_eq!(at(40.0, "solo"), Some([10.0, 0.0, 40.0, 16.0]));
    assert_eq!(at(40.0, "fx"), Some([45.0, 0.0, 65.0, 10.0]));
    // Опустевшая группа не занимает ни места, ни промежутка.
    assert_eq!(at(20.0, "solo"), None);
    assert_eq!(at(20.0, "fx"), Some([10.0, 0.0, 30.0, 10.0]));
}

#[test]
fn a_group_is_as_tall_as_its_tallest_item() {
    let project = by_content(json!({"cross-align": 1}));
    let view = View::new(&project, (200.0, 60.0));
    assert_eq!(view.area("mute"), Some([10.0, 6.0, 30.0, 16.0]));
    // Заданный размер важнее содержимого.
    let project = by_content(json!({"cross-align": 1, "height": 40, "width": 70}));
    let view = View::new(&project, (200.0, 60.0));
    assert_eq!(view.area("mute"), Some([10.0, 30.0, 30.0, 40.0]));
    assert_eq!(view.area("fx"), Some([85.0, 0.0, 105.0, 10.0]));
}

#[test]
fn a_scaled_row_has_no_gaps_or_overlaps() {
    let odd = json!({"props": {"width": 21}});
    let project = row(
        json!({"props": {"gap": 0, "x": 3}}),
        [odd.clone(), odd.clone(), odd],
    );
    let view = View::with(&project, None, Scale::Large, (300.0, 90.0), &[]);
    let sides: Vec<[f32; 2]> = columns(&view).into_iter().flatten().collect();
    assert_eq!(sides[0][1], sides[1][0]);
    assert_eq!(sides[1][1], sides[2][0]);
    assert!(sides.iter().all(|[left, right]| right - left == 32.0));
}
