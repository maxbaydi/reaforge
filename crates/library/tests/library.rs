//! Библиотека: встроенные и свои заготовки, наборы иконок, каталог Iconify.

use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;

use art::Plan;
use catalog::Panel;
use library::{IconError, Iconify, Item, Library, Part, SIGN_SETS};
use project::{Credit, File, Glyph, Icon, Palette, Project, Role, Shape};
use theme_io::Color;

fn builtin() -> Vec<Item> {
    Library::new("нет такой папки".into()).items()
}

fn palettes() -> Vec<(String, Palette)> {
    let named = |item: Item| match item.part {
        Part::Palette(palette) => Some((item.names.0, palette)),
        _ => None,
    };
    builtin().into_iter().filter_map(named).collect()
}

fn contrast(a: Color, b: Color) -> f32 {
    let linear = |channel: u8| {
        let channel = f32::from(channel) / 255.0;
        match channel <= 0.04045 {
            true => channel / 12.92,
            false => ((channel + 0.055) / 1.055).powf(2.4),
        }
    };
    let light = |c: Color| 0.2126 * linear(c.r) + 0.7152 * linear(c.g) + 0.0722 * linear(c.b);
    let (a, b) = (light(a), light(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Сервер, который отвечает одинаково на запросы с этим началом адреса.
fn serve(answers: Vec<(&'static str, &'static str)>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
            let request = lines.next().unwrap().unwrap();
            while lines.next().is_some_and(|line| !line.unwrap().is_empty()) {}
            let path = request.split(' ').nth(1).unwrap();
            let known = answers.iter().find(|(start, _)| path.starts_with(start));
            let (status, body) = match known {
                Some((_, body)) => ("200 OK", *body),
                None => ("404 Not Found", "404"),
            };
            let length = body.len();
            let head =
                format!("HTTP/1.1 {status}\r\nContent-Length: {length}\r\nConnection: close");
            write!(stream, "{head}\r\n\r\n{body}").unwrap();
        }
    });
    address
}

#[test]
fn builtin_palettes_are_complete_and_readable() {
    let palettes = palettes();
    assert!(palettes.len() >= 8, "{}", palettes.len());
    for (name, palette) in &palettes {
        let written = serde_json::to_value(palette).unwrap();
        assert_eq!(
            written.as_object().unwrap().len(),
            Role::ALL.len(),
            "{name}"
        );
        for ground in [
            Role::Ground,
            Role::Panel,
            Role::PanelRaised,
            Role::PanelSunken,
            Role::Selected,
        ] {
            for (ink, least) in [
                (Role::Text, 4.5),
                (Role::TextBright, 4.5),
                (Role::TextQuiet, 3.0),
            ] {
                let ratio = contrast(palette.color(ink), palette.color(ground));
                assert!(ratio >= least, "{name}: {ink:?} на {ground:?} — {ratio:.2}");
            }
        }
        let on_control = contrast(palette.color(Role::Text), palette.color(Role::Control));
        assert!(
            on_control >= 4.5,
            "{name}: текст на кнопке — {on_control:.2}"
        );
        let in_field = contrast(palette.color(Role::Text), palette.color(Role::Field));
        assert!(in_field >= 4.5, "{name}: текст в поле — {in_field:.2}");
        let lamps = [Role::Mute, Role::Solo, Role::Record, Role::Automation];
        let lamps: BTreeSet<_> = lamps.map(|role| palette.color(role).to_string()).into();
        assert_eq!(lamps.len(), 4, "{name}: лампы различаются");
    }
    assert!(palettes.iter().any(|(_, palette)| {
        let light = palette.color(Role::Panel);
        u32::from(light.r) + u32::from(light.g) + u32::from(light.b) > 500
    }));
}

#[test]
fn every_builtin_look_can_be_drawn() {
    let mut kinds = BTreeSet::new();
    for item in builtin() {
        let Part::Skin(shape) = item.part else {
            continue;
        };
        kinds.insert(match shape {
            Shape::Button(_) => 0,
            Shape::Fader(_) => 1,
            Shape::Knob(_) => 2,
            Shape::Meter(_) => 3,
            Shape::Row(_) => 4,
            Shape::Plate(_) => 5,
            Shape::Item(_) => 6,
            Shape::Scroll(_) => 7,
        });
        let sample = art::sample(&shape, &Palette::default());
        assert!(
            sample.pixels().any(|pixel| pixel[3] > 0),
            "{}",
            item.names.0
        );
    }
    assert_eq!(kinds.len(), 8, "заготовки есть для всех родов");
    let names: Vec<_> = builtin().into_iter().map(|item| item.names).collect();
    assert!(
        names
            .iter()
            .all(|(russian, english)| !russian.is_empty() && !english.is_empty())
    );
}

#[test]
fn builtin_clips_keep_the_wave_inside() {
    // REAPER рисует волну до самого края клипа: из просвета она бы торчала.
    let looks = builtin().into_iter().filter_map(|item| match item.part {
        Part::Skin(Shape::Item(skin)) => Some((item.names.0, skin.gap)),
        _ => None,
    });
    let looks: Vec<_> = looks.collect();
    assert_eq!(looks.len(), 4);
    for (name, gap) in looks {
        assert_eq!(gap, 0.0, "{name}");
    }
}

#[test]
fn own_parts_are_kept_between_projects() {
    let folder = tempfile::tempdir().unwrap();
    let library = Library::new(folder.path().join("library"));
    let own = |library: &Library| -> Vec<Item> {
        let items = library.items().into_iter();
        items.filter(Item::is_own).collect()
    };
    assert_eq!(own(&library), []);
    let mut palette = Palette::default();
    palette.set(Role::Accent, Color::new(255, 0, 128));
    library
        .save("Ночь: 2", Part::Palette(palette.clone()))
        .unwrap();
    let skin = Project::starter().art.skins[0].shape.clone();
    library.save("Ночь: 2", Part::Skin(skin.clone())).unwrap();
    let saved = own(&Library::new(folder.path().join("library")));
    let parts: Vec<_> = saved.iter().map(|item| item.part.clone()).collect();
    assert_eq!(parts, [Part::Palette(palette.clone()), Part::Skin(skin)]);
    assert_eq!(saved[0].names.0, "Ночь: 2");

    // То же имя и тот же род — замена.
    palette.set(Role::Accent, Color::new(0, 255, 0));
    library
        .save("Ночь: 2", Part::Palette(palette.clone()))
        .unwrap();
    assert_eq!(own(&library).len(), 2);
    assert_eq!(own(&library)[0].part, Part::Palette(palette));
    library.remove(&own(&library)[0]).unwrap();
    assert_eq!(own(&library).len(), 1);
    std::fs::write(folder.path().join("library/чужой.json"), "{").unwrap();
    assert_eq!(own(&library).len(), 1, "повреждённый файл не мешает");
}

const LUCIDE: &str = r#"{"prefix":"lucide","width":24,"height":24,
  "aliases":{"trash-2":{"parent":"trash"},"redo-2":{"parent":"undo-2","hFlip":true}},
  "icons":{"trash":{"body":"<path d=\"M2 2h20v20H2z\"/>"},"undo-2":{"body":"<path d=\"M2 2h6v6H2z\"/>"}}}"#;
const COLLECTIONS: &str = r#"{"lucide":{"name":"Lucide","author":{"name":"Lucide Contributors","url":"https://a"},"license":{"title":"ISC","spdx":"ISC","url":"https://b"}}}"#;
const SEARCH: &str = r#"{"icons":["lucide:trash-2","lucide:nope"],"collections":{"lucide":{"name":"Lucide","author":{"name":"Lucide Contributors"},"license":{"title":"ISC"}}}}"#;

#[test]
fn a_sign_set_replaces_the_signs_of_the_theme() {
    let address = serve(vec![
        ("/collections?", COLLECTIONS),
        ("/lucide.json?", LUCIDE),
    ]);
    let signs = Iconify::new(&address).signs(&SIGN_SETS[0]).unwrap();
    let icons: Vec<Icon> = signs.files.keys().copied().collect();
    assert_eq!(icons.len(), 3, "только то, что каталог нашёл: {icons:?}");
    assert!(
        signs.files[&Icon::Redo]
            .svg()
            .unwrap()
            .contains("scale(-1 1)")
    );
    assert_ne!(signs.files[&Icon::Undo], signs.files[&Icon::Redo]);

    let mut project = Project::starter();
    let before = Plan::new(&project);
    signs.put(&mut project.art);
    assert_eq!(project.problems(), []);
    assert_ne!(before, Plan::new(&project));
    let credit = Credit {
        title: "Lucide".into(),
        author: "Lucide Contributors".into(),
        license: "ISC".into(),
        link: "https://b".into(),
    };
    assert_eq!(project.art.credits["lucide"], credit);
    Plan::new(&project)
        .files()
        .expect("знаки каталога рисуются");

    // Второй набор заменяет первый, свои рисунки остаются.
    let own = File::new(b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 1 1'/>".to_vec());
    project.art.files.insert("moon.svg".into(), own);
    let picture = project
        .art
        .images
        .entry("track_mute_on".into())
        .or_default();
    picture.glyph = Some("file:moon.svg".parse().unwrap());
    project.art.clear_signs();
    let files: Vec<&String> = project.art.files.keys().collect();
    assert_eq!(files, ["moon.svg"]);
    assert!(project.art.credits.is_empty() && project.art.signs.is_empty());
}

#[test]
fn icons_are_found_by_word() {
    let address = serve(vec![
        (
            "/search?query=%D0%BA%D0%BE%D1%80%D0%B7%D0%B8%D0%BD%D0%B0%26x",
            SEARCH,
        ),
        ("/lucide.json?", LUCIDE),
    ]);
    let found = Iconify::new(&address).search("корзина&x").unwrap();
    assert_eq!(found.len(), 1, "у второй иконки нет рисунка");
    assert_eq!(found[0].id, "lucide:trash-2");
    let mut project = Project::starter();
    let file = found[0].put(&mut project.art);
    assert!(project.art.files.contains_key(&file) && project.art.credits.contains_key("lucide"));
    assert_eq!(project.art.credits["lucide"].license, "ISC");
}

#[test]
fn an_unavailable_catalogue_is_an_error() {
    let missing = Iconify::new(&serve(vec![]));
    assert!(matches!(
        missing.search("лупа"),
        Err(IconError::Refused(404))
    ));
    let broken = Iconify::new(&serve(vec![("/search?", "<html>")]));
    assert!(matches!(
        broken.search("лупа"),
        Err(IconError::BadAnswer(_))
    ));
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let nobody = Iconify::new(&format!("http://127.0.0.1:{port}"));
    assert!(matches!(
        nobody.signs(&SIGN_SETS[0]),
        Err(IconError::Offline(_))
    ));
}

#[test]
fn every_sign_set_names_the_same_signs() {
    let known: Vec<Vec<Icon>> = SIGN_SETS
        .iter()
        .map(|set| set.names().map(|(icon, _)| icon).collect())
        .collect();
    assert!(known[0].len() > 50);
    assert!(known.iter().all(|icons| *icons == known[0]));
    let unique: BTreeSet<_> = known[0].iter().collect();
    assert_eq!(unique.len(), known[0].len());
}

#[test]
fn showcase_is_a_theme_of_its_own() {
    let (showcase, starter) = (library::showcase(), Project::starter());
    assert_eq!(showcase.name, "Атриум");
    assert_eq!(showcase.problems(), []);
    assert_ne!(showcase.palette, starter.palette);
    // Своих рисунков в теме нет: всё нарисовано видами редактора.
    assert!(showcase.art.files.is_empty());
    let skins = |project: &Project| project.art.skins.len();
    assert!(skins(&showcase) > skins(&starter));
}

#[test]
fn cube_is_the_studio_rebuilt_after_another_program() {
    let (cube, studio) = (library::cube(), library::studio());
    assert_eq!(cube.name, "Куб");
    assert_eq!(cube.problems(), []);
    assert_ne!(cube.palette, studio.palette);
    // Вместо иконок на главных кнопках буквы.
    let letter = |image: &str| {
        cube.art
            .images
            .get(image)
            .and_then(|picture| picture.glyph.clone())
    };
    assert_eq!(letter("track_mute_off"), Some(Glyph::Text("M".to_owned())));
    assert_eq!(letter("track_solo_on"), Some(Glyph::Text("S".to_owned())));
    // Новых рисунков из файлов тема не добавила: всё сделано видами редактора.
    let mut files = cube.art.files.iter();
    assert!(files.all(|(name, file)| studio.art.files.get(name) == Some(file)));
    assert!(cube.font_files.is_empty());
    // Панели не красятся в цвет трека: его несут блок с номером и имя в микшере.
    let stripe = cube.panels[&Panel::Track]
        .elements
        .iter()
        .find(|element| element.id == "custom.stripe");
    assert!(stripe.is_some());
}

#[test]
fn studio_is_a_theme_with_its_own_drawings() {
    let (studio, starter) = (library::studio(), Project::starter());
    assert_eq!(studio.name, "Студия");
    assert_eq!(studio.problems(), []);
    assert_ne!(studio.palette, starter.palette);
    // Иконки, два движка фейдеров и панорама микшера нарисованы для темы и лежат в
    // ней самой.
    assert!(studio.art.signs.len() > 50);
    assert!(
        studio
            .art
            .signs
            .values()
            .all(|file| studio.art.files.contains_key(file))
    );
    assert_eq!(studio.art.files.len(), studio.art.signs.len() + 3);
    // Шрифт REAPER носит с собой: в тему он не вложен.
    assert!(studio.fonts.iter().all(|font| font.face == "Inter"));
    assert!(studio.font_files.is_empty());
    // Одинаковых видов в теме нет.
    let skins = &studio.art.skins;
    for (index, skin) in skins.iter().enumerate() {
        let twin = skins[..index]
            .iter()
            .find(|known| known.shape == skin.shape);
        assert_eq!(
            twin.map(|twin| &twin.id),
            None,
            "двойник вида «{}»",
            skin.id
        );
    }
}
