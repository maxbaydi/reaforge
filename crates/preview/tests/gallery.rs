//! Картинки темы в предпросмотре: какая выбрана и как передаётся в окно.

use art::Plan;
use catalog::{Flag, Kind, Panel, Property};
use preview::{Board, Gallery, Piece, State};
use project::{Custom, Drawing, Element, Picture, Project, Props, Scale, Style, Value};

fn state(panel: Panel, flags: &[Flag]) -> State {
    let (width, height) = match panel {
        Panel::Mixer | Panel::MasterMixer => (84.0, 400.0),
        Panel::Transport => (1200.0, 44.0),
        _ => (420.0, 96.0),
    };
    let mut state = State::new(width, height);
    state.flags.extend(flags);
    state
}

fn pieces(project: &Project, panel: Panel, state: &State) -> Vec<Piece> {
    let board = Board::new(project, panel, None, Scale::Normal).expect("шаблон без ошибок");
    board.arrange(state)
}

/// Имя картинки, которую показывает элемент шаблона.
fn image(panel: Panel, id: &str, state: &State) -> String {
    let pieces = pieces(&Project::starter(), panel, state);
    let piece = pieces.into_iter().find(|piece| piece.id == id);
    let piece = piece.unwrap_or_else(|| panic!("нет {id}"));
    piece.image.unwrap_or_else(|| panic!("у {id} нет картинки"))
}

#[test]
fn buttons_follow_the_state_of_the_track() {
    use Flag::{Armed, Folder, FolderEnd, HasEffects, HasSends};
    for (panel, id, flags, expected) in [
        (Panel::Track, "mute", [].as_slice(), "track_mute_off"),
        (Panel::Track, "recarm", &[], "track_recarm_off"),
        (Panel::Track, "recarm", &[Armed], "track_recarm_on"),
        (Panel::Track, "folder", &[], "track_folder_off"),
        (Panel::Track, "folder", &[Folder], "track_folder_on"),
        (Panel::Track, "folder", &[FolderEnd], "track_folder_last"),
        (Panel::Track, "fx", &[], "track_fx_empty"),
        (Panel::Track, "fx", &[HasEffects], "track_fx_norm"),
        (Panel::Track, "io", &[HasSends], "track_io_s"),
        (Panel::Mixer, "recarm", &[Armed], "mcp_recarm_on"),
        (Panel::MasterTrack, "mute", &[], "track_mute_off"),
        (Panel::Envelope, "bypass", &[], "envcp_bypass_off"),
        (Panel::Transport, "play", &[], "transport_play"),
        // Поле темпа — кнопка, хотя в раскладке это текст.
        (Panel::Transport, "bpm.tap", &[], "transport_bpm"),
    ] {
        assert_eq!(image(panel, id, &state(panel, flags)), expected, "{id}");
    }
}

#[test]
fn states_that_change_pictures_are_listed() {
    let flags = |panel, id| Gallery::flags(panel, id).collect::<Vec<_>>();
    assert_eq!(flags(Panel::Mixer, "recarm"), [Flag::Armed]);
    assert_eq!(flags(Panel::Mixer, "meter"), [Flag::Armed]);
    let folder = [Flag::Folder, Flag::FolderEnd];
    assert_eq!(flags(Panel::Track, "folder"), folder);
    assert_eq!(flags(Panel::Track, "mute"), []);
    assert_eq!(flags(Panel::MasterMixer, "meter"), [], "мастер не пишет");
}

#[test]
fn all_buttons_can_be_shown_lit() {
    let lit = |panel, id| {
        let mut state = state(panel, &[]);
        state.lit = true;
        image(panel, id, &state)
    };
    assert_eq!(lit(Panel::Track, "mute"), "track_mute_on");
    assert_eq!(lit(Panel::Track, "solo"), "track_solo_on");
    assert_eq!(lit(Panel::Mixer, "fx"), "mcp_fx_norm");
    assert_eq!(lit(Panel::Transport, "play"), "transport_play_on");
    // Работающая огибающая и так светится.
    assert_eq!(lit(Panel::Envelope, "bypass"), "envcp_bypass_off");
    // У этой кнопки включённого вида нет.
    assert_eq!(lit(Panel::Track, "folder"), "track_folder_off");
}

#[test]
fn own_button_shows_its_own_picture() {
    let mut project = Project::starter();
    let design = project.panels.get_mut(&Panel::Track).unwrap();
    let place = [Property::Width, Property::Height].map(|side| (side, Value::Number(20.0)));
    design.elements.push(Element {
        id: "custom.freeze".into(),
        custom: Some(Custom {
            action: "40001".into(),
            ..Custom::default()
        }),
        style: Style {
            props: Props::from(place),
            ..Style::default()
        },
    });
    let pieces = pieces(&project, Panel::Track, &state(Panel::Track, &[]));
    let own = pieces.iter().find(|piece| piece.id == "custom.freeze");
    let image = own.and_then(|piece| piece.image.clone()).unwrap();
    let gallery = Gallery::new(&Plan::for_panel(&project, Panel::Track), Scale::Normal).unwrap();
    assert!(gallery.contains(&image), "{image}");
}

#[test]
fn gallery_has_a_picture_for_every_button() {
    let project = Project::starter();
    for panel in Panel::ALL {
        for scale in Scale::ALL {
            let gallery = Gallery::new(&Plan::for_panel(&project, panel), scale).unwrap();
            let buttons = pieces(&project, panel, &state(panel, &[]));
            let buttons = buttons.iter().filter(|piece| piece.kind == Kind::Button);
            for piece in buttons {
                let image = piece.image.as_deref().unwrap();
                assert!(gallery.contains(image), "{panel:?} {image}");
            }
            assert!(gallery.styles().concat().contains("data:image/png;base64,"));
            assert!(
                !gallery.styles().concat().contains('<'),
                "стили не закроют свой тег"
            );
        }
    }
}

#[test]
fn unreadable_picture_is_reported() {
    let mut project = Project::starter();
    let picture = Picture {
        file: Some(Drawing {
            normal: "нет.svg".into(),
            ..Drawing::default()
        }),
        ..Picture::default()
    };
    project.art.images.insert("track_mute_off".into(), picture);
    let error = Gallery::new(&Plan::for_panel(&project, Panel::Track), Scale::Normal);
    assert!(error.unwrap_err().to_string().contains("нет.svg"));
}

#[test]
fn panel_background_follows_selection_and_folder() {
    use Flag::{Folder, Selected};
    for (panel, flags, expected) in [
        (Panel::Track, [].as_slice(), "tcp_bg"),
        (Panel::Track, &[Selected], "tcp_bgsel"),
        (Panel::Track, &[Folder], "tcp_folderbg"),
        (Panel::Track, &[Folder, Selected], "tcp_folderbgsel"),
        (Panel::MasterMixer, &[Folder], "mcp_mainbg"),
        (Panel::MasterMixer, &[Folder, Selected], "mcp_mainbgsel"),
        (Panel::Transport, &[Selected], "transport_bg"),
    ] {
        let image = Gallery::frame(panel, &flags.iter().copied().collect());
        assert_eq!(image, expected, "{panel:?} {flags:?}");
    }
    let flags = |panel| Gallery::flags(panel, "").collect::<Vec<_>>();
    assert_eq!(flags(Panel::Mixer), [Folder, Selected]);
    assert_eq!(flags(Panel::Envelope), [Selected]);
    assert_eq!(flags(Panel::Transport), []);
}

/// Проверено в REAPER 7.84: фон группы он кладёт под размер такта, выделение и
/// скорость.
#[test]
fn a_group_background_lies_under_three_parts_of_the_transport() {
    let mut project = Project::starter();
    let gallery = |project: &Project| Gallery::new(&Plan::new(project), Scale::Normal);
    let plain = gallery(&project).expect("картинки рисуются");
    assert!(!plain.is_own("transport_group_bg"));
    assert_eq!(plain.under(Panel::Transport, "rate"), None);
    let picture = project.art.images.entry("transport_group_bg".into());
    picture.or_default().face = Some(project::Paint::role(project::Role::Accent));
    let gallery = gallery(&project).expect("картинки рисуются");
    for (panel, id, expected) in [
        (Panel::Transport, "rate", Some("transport_group_bg")),
        (Panel::Transport, "sel", Some("transport_group_bg")),
        (Panel::Transport, "curtimesig", Some("transport_group_bg")),
        (Panel::Transport, "status", None),
        (Panel::Mixer, "rate", None),
    ] {
        assert_eq!(gallery.under(panel, id), expected, "{panel:?} {id}");
    }
}
