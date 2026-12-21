//! Файл цветов и шрифтов `.ReaperTheme`.

use theme_io::{Color, ColorFile, Drawmode, Font, FontSlot, image_folder};

#[test]
fn file_has_both_sections_in_order() {
    let mut file = ColorFile::new("My Theme");
    file.set_color("col_main_bg2", Color::new(0x10, 0x20, 0x30));
    file.set_number("col_nodarkmodemiscwnd", 1);
    assert_eq!(
        file.to_text(),
        "[color theme]\ncol_main_bg2=3153936\ncol_nodarkmodemiscwnd=1\n\
         [REAPER]\nui_img=My Theme\n"
    );
}

#[test]
fn image_folder_is_readable_by_reaper_in_any_code_page() {
    assert_eq!(image_folder("My Theme 1.5"), "My Theme 1.5");
    let folders = ["Новая тема", "Новая тема 2", "Größe"].map(image_folder);
    assert!(folders.iter().all(|name| name.is_ascii()), "{folders:?}");
    assert!(folders[0] != folders[1] && folders[1] != folders[2]);
    // Имя не меняется от запуска к запуску: по нему тема узнаёт свою папку.
    assert_eq!(folders[0], image_folder("Новая тема"));
    let text = ColorFile::new("Новая тема").to_text();
    assert!(
        text.ends_with(&format!("ui_img={}\n", folders[0])),
        "{text}"
    );
}

#[test]
fn second_value_replaces_the_first() {
    let mut file = ColorFile::new("T");
    file.set_number("a", 1);
    file.set_number("b", 2);
    file.set_number("a", 3);
    assert!(
        file.to_text()
            .starts_with("[color theme]\na=3\nb=2\n[REAPER]")
    );
}

#[test]
fn drawmode_packs_blend_and_opacity() {
    // Значения из стандартной темы REAPER 7: 196608 — обычный, непрозрачный.
    let word = |blend, alpha| Drawmode { blend, alpha }.to_number();
    assert_eq!(word(0, 1.0), 196_608);
    assert_eq!(word(0, 0.0), 131_072);
    assert_eq!(word(2, 0.5), 163_842);
    assert_eq!(word(0, 7.0), word(0, 1.0));
}

#[test]
fn font_matches_the_line_written_by_reaper() {
    // `lb_font` и `mi_font` из темы, сохранённой самим REAPER.
    let regular = Font {
        face: "Segoe UI".into(),
        size: 12,
        weight: 400,
        italic: false,
    };
    assert_eq!(
        regular.encode(),
        "F4FFFFFF0000000000000000000000009001000000000001030205025365676F65205549\
         00000000000000000000000000000000000000000000000040"
    );
    let medium = Font {
        weight: 500,
        ..regular
    };
    assert!(medium.encode().ends_with("A4"));
}

#[test]
fn font_goes_to_its_slot() {
    let font = Font {
        face: "Inter".into(),
        size: 13,
        weight: 400,
        italic: false,
    };
    let mut file = ColorFile::new("T");
    file.set_font(FontSlot::User(3), font.clone());
    file.set_font(FontSlot::Transport, font.clone());
    let text = file.to_text();
    // Номер 3 в раскладке REAPER ищет под ключом `user_font2`.
    assert!(text.contains(&format!("\nuser_font2={}\n", font.encode())));
    assert!(text.contains("\ntrans_font="));
}

#[test]
fn long_and_non_ascii_faces_stay_inside_the_structure() {
    let length = Font {
        face: "A".into(),
        size: 10,
        weight: 400,
        italic: true,
    }
    .encode()
    .len();
    for face in [
        "Очень длинное название шрифта для проверки",
        &"x".repeat(80),
    ] {
        let font = Font {
            face: face.into(),
            size: 10,
            weight: 400,
            italic: true,
        };
        assert_eq!(font.encode().len(), length, "{face}");
    }
}

#[test]
fn hex_color_round_trip_and_errors() {
    assert_eq!("#0af".parse(), Ok(Color::new(0x00, 0xaa, 0xff)));
    assert_eq!("102030".parse(), Ok(Color::new(0x10, 0x20, 0x30)));
    assert_eq!(Color::new(0x10, 0x20, 0x30).to_string(), "#102030");
    for bad in ["", "#12", "#12345g", "#1234567", "#ёж", "##123"] {
        assert!(bad.parse::<Color>().is_err(), "{bad}");
    }
}
