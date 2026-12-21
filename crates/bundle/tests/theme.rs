//! Состав готовой темы.

use bridge::install;
use bundle::{BuildError, theme};
use project::{Credit, Drawing, File, Picture, Project};

#[test]
fn contains_layout_colors_and_pictures_for_every_scale() {
    let folder = tempfile::tempdir().unwrap();
    let project = Project::starter();
    let installed = install(&theme(&project).unwrap(), folder.path()).unwrap();
    let pictures = folder.path().join(theme_io::image_folder(&project.name));
    for file in [
        "rtconfig.txt",
        "track_mute_on.png",
        "track_mute_on_ol.png",
        "150/tcp_pan_knob_stack.png",
        "200/transport_play.png",
    ] {
        assert!(pictures.join(file).is_file(), "нет {file}");
    }
    let colors = std::fs::read_to_string(installed.path).unwrap();
    assert!(colors.contains("ui_img"), "{colors}");
}

#[test]
fn names_the_authors_of_borrowed_icons() {
    let folder = tempfile::tempdir().unwrap();
    let mut project = Project::starter();
    let credits = |project: &Project| {
        install(&theme(project).unwrap(), folder.path()).unwrap();
        let pictures = folder.path().join(theme_io::image_folder(&project.name));
        std::fs::read_to_string(pictures.join("credits.txt")).ok()
    };
    assert_eq!(credits(&project), None);
    let credit = Credit {
        title: "Lucide".into(),
        author: "Lucide Contributors".into(),
        license: "ISC".into(),
        link: "https://lucide.dev".into(),
    };
    project.art.credits.insert("lucide".into(), credit);
    let line = "Lucide — Lucide Contributors — ISC — https://lucide.dev\n";
    assert_eq!(credits(&project).as_deref(), Some(line));
}

#[test]
fn explains_why_a_theme_cannot_be_built() {
    let mut project = Project::starter();
    let picture = Picture {
        file: Some(Drawing {
            normal: "moon.svg".into(),
            ..Drawing::default()
        }),
        ..Picture::default()
    };
    project.art.images.insert("track_mute_on".into(), picture);
    assert!(matches!(theme(&project), Err(BuildError::Project(problems)) if problems.len() == 1));
    let broken = File::new(b"<svg".to_vec());
    project.art.files.insert("moon.svg".into(), broken);
    assert!(matches!(theme(&project), Err(BuildError::Art(_))));
}
