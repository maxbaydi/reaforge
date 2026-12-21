//! Свои иконки из файлов: какой знак или картинку меняет файл с таким именем.

use std::collections::BTreeSet;

use art::Plan;
use library::{Purpose, words};
use project::{Art, File, Glyph, Icon, Project, Scale};

const SVG: &str =
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 8"><path d="M1 1h6v6H1z"/></svg>"#;

fn svg() -> File {
    File::new(SVG.into())
}

fn signs(name: &str) -> Vec<Icon> {
    match Purpose::of(name) {
        Some(Purpose::Signs(icons)) => icons,
        other => panic!("«{name}» понято как {other:?}"),
    }
}

#[test]
fn a_file_is_named_after_its_sign() {
    assert_eq!(signs("mute"), [Icon::Mute]);
    assert_eq!(signs("Record-Auto"), [Icon::RecordAuto]);
    assert_eq!(signs("record_auto"), [Icon::RecordAuto]);
    assert_eq!(signs("record auto"), [Icon::RecordAuto]);
    for icon in Icon::ALL {
        assert_eq!(signs(icon.name()), [icon], "{}", icon.name());
    }
}

#[test]
fn common_words_are_understood_in_both_languages() {
    assert_eq!(signs("Мьют"), [Icon::Mute]);
    assert_eq!(signs("volume-x"), [Icon::Mute]);
    assert_eq!(signs("m"), [Icon::Mute]);
    assert_eq!(signs("rec"), [Icon::Record]);
    assert_eq!(signs("запись"), [Icon::Record]);
    assert_eq!(signs("loop"), [Icon::Repeat]);
    assert_eq!(signs("сохранить"), [Icon::Save]);
    assert_eq!(signs("fx"), [Icon::Effects]);
}

#[test]
fn names_of_popular_sets_are_understood() {
    // Tabler, Phosphor, Lucide.
    assert_eq!(signs("device-floppy"), [Icon::Save]);
    assert_eq!(signs("floppy-disk-bold"), [Icon::Save]);
    assert_eq!(signs("grid-3x3"), [Icon::Grid]);
    assert_eq!(signs("trash-2"), [Icon::Remove]);
    // Так файлы называет сайт Material Symbols.
    let material = "visibility_off_24dp_E8EAED_FILL0_wght400_GRAD0_opsz24";
    assert_eq!(signs(material), [Icon::Hidden]);
    // Одна стрелка служит и папке, и кнопке «вниз».
    let arrow: BTreeSet<Icon> = signs("chevron-down").into_iter().collect();
    assert_eq!(arrow, BTreeSet::from([Icon::Down, Icon::FolderOpen]));
}

#[test]
fn sizes_and_prefixes_do_not_matter() {
    for name in [
        "mute@2x",
        "mute-24",
        "mute_24px",
        "icon-mute",
        "ic_mute_24dp",
        "btn mute",
    ] {
        assert_eq!(signs(name), [Icon::Mute], "{name}");
    }
}

#[test]
fn a_state_in_the_name_limits_the_file_to_that_state() {
    let lit = |name: &str| Purpose::of(name);
    assert_eq!(lit("mute-on"), Some(Purpose::State(vec![Icon::Mute], true)));
    assert_eq!(
        lit("mute_off"),
        Some(Purpose::State(vec![Icon::Mute], false))
    );
    assert_eq!(
        lit("solo active"),
        Some(Purpose::State(vec![Icon::Solo], true))
    );
    // «eye-off» — знак из набора, а не выключенный глаз.
    assert_eq!(signs("eye-off"), [Icon::Hidden]);
}

#[test]
fn an_image_name_of_reaper_means_that_image() {
    let image = |name: &str| Some(Purpose::Image(name.to_owned()));
    assert_eq!(Purpose::of("track_mute_on"), image("track_mute_on"));
    assert_eq!(Purpose::of("toolbar_save"), image("toolbar_save"));
    // Фейдеры и фоны — не кнопки: знака на них нет.
    assert_eq!(Purpose::of("mcp_volthumb"), None);
}

#[test]
fn unknown_names_are_refused() {
    for name in ["", "24", "sunset", "моя картинка", "on"] {
        assert_eq!(Purpose::of(name), None, "{name}");
    }
}

#[test]
fn every_sign_has_words_and_no_word_belongs_to_two() {
    let mut known = BTreeSet::new();
    for icon in Icon::ALL {
        let all: Vec<&str> = words(icon).collect();
        assert!(!all.is_empty(), "{}", icon.name());
        for word in all {
            assert!(known.insert(word), "«{word}» — у двух знаков");
        }
    }
}

#[test]
fn a_file_replaces_only_its_own_sign() {
    let mut art = Art::default();
    Purpose::of("mute").unwrap().put(svg(), &mut art);
    Purpose::of("save").unwrap().put(svg(), &mut art);
    assert_eq!(art.signs.len(), 2);
    let file = &art.signs[&Icon::Mute];
    assert_eq!(file, "own/signs/mute.svg");
    assert!(art.files.contains_key(file));
    // Второй файл того же знака встаёт на место первого.
    let other = File::new(SVG.replace("h6", "h5").into_bytes());
    Purpose::of("m").unwrap().put(other.clone(), &mut art);
    assert_eq!(art.files["own/signs/mute.svg"], other);
    assert_eq!((art.signs.len(), art.files.len()), (2, 2));
}

#[test]
fn a_state_reaches_every_panel() {
    let mut art = Art::default();
    Purpose::of("mute-on").unwrap().put(svg(), &mut art);
    assert!(art.signs.is_empty());
    let glyph = Some(Glyph::File("own/signs/mute-on.svg".into()));
    for image in ["track_mute_on", "mcp_mute_on", "item_mute_on"] {
        assert_eq!(art.images[image].glyph, glyph, "{image}");
    }
    assert!(!art.images.contains_key("track_mute_off"));
}

#[test]
fn the_theme_with_own_icons_is_drawn() {
    let mut project: Project = library::showcase();
    for name in ["mute", "solo-on", "toolbar_save", "запись"] {
        Purpose::of(name).unwrap().put(svg(), &mut project.art);
    }
    assert_eq!(project.problems(), []);
    let plan = Plan::new(&project);
    plan.sprites(Scale::Normal).unwrap();
}

#[test]
fn the_closest_name_wins_when_files_compete() {
    let files = ["m", "mute", "volume-x", "sunset", "chevron-down", "down"];
    let files = files
        .iter()
        .map(|name| ((*name).to_owned(), *name))
        .collect();
    let sorted = library::sort_out(files);
    let chosen = |icon: Icon| {
        let mut chosen = sorted.chosen.iter();
        let found = chosen.find(|(_, purpose)| *purpose == Purpose::Signs(vec![icon]));
        found.map(|(name, _)| *name)
    };
    assert_eq!(chosen(Icon::Mute), Some("mute"));
    assert_eq!(chosen(Icon::Down), Some("down"));
    // Стрелка из набора осталась папке: для «вниз» нашёлся файл точнее.
    assert_eq!(chosen(Icon::FolderOpen), Some("chevron-down"));
    assert_eq!(sorted.unused, ["m", "volume-x", "sunset"]);
}
