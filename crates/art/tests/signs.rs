//! Знаки кнопок: какие состояния меняются вместе и какой рисунок годится в знаки.

use std::collections::BTreeSet;

use art::Plan;
use catalog::Panel;
use project::{File, Project};

#[test]
fn a_new_icon_goes_to_all_states_with_the_same_sign() {
    let project = Project::starter();
    let kin = |plan: Plan, image: &str| -> BTreeSet<String> {
        art::kin(plan.slots(), image).into_iter().collect()
    };
    let named = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
    let track = || Plan::for_panel(&project, Panel::Track);
    assert_eq!(
        kin(track(), "track_mute_on"),
        named(&["track_mute_on", "track_mute_off"])
    );
    // Защита от соло нарисована другим знаком и остаётся прежней.
    assert!(!kin(track(), "track_solo_off").contains("tcp_solodefeat_on"));
    let windows = || Plan::for_windows(&project);
    let metro = named(&["toolbar_metro_off", "toolbar_metro_on"]);
    assert_eq!(kin(windows(), "toolbar_metro_on"), metro);
    // Открытый и закрытый замок — разные знаки.
    assert_eq!(
        kin(windows(), "toolbar_lock_on"),
        named(&["toolbar_lock_on"])
    );
    assert!(kin(windows(), "нет такой").is_empty());
}

/// Знака, который объединил бы фоны и метки, у них нет: каждый правят отдельно.
#[test]
fn grounds_and_marks_are_changed_one_by_one() {
    let plan = Plan::new(&Project::starter());
    for name in [
        "tab_down",
        "tab_down_sel",
        "piano_white_key_sel",
        "meter_mute",
        "tcp_infoblock_env",
    ] {
        assert_eq!(art::kin(plan.slots(), name), [name]);
    }
}

#[test]
fn an_opaque_picture_is_noticed() {
    let vector = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 8"><path d="M1 1h6v6H1z"/></svg>"#;
    let vector = File::new(vector.into());
    assert!(!art::is_solid(&vector));
    let solid = image::RgbaImage::from_pixel(4, 4, image::Rgba([9, 9, 9, 255]));
    let mut clear = solid.clone();
    clear.put_pixel(0, 0, image::Rgba([0, 0, 0, 0]));
    assert!(art::is_solid(&File::new(art::png(&solid))));
    assert!(!art::is_solid(&File::new(art::png(&clear))));
}
