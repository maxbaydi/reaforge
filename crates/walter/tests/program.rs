//! Макеты, параметры темы и общие настройки `rtconfig.txt`.

use walter::{Env, Program};

const NESTED: &str = "\
set tcp.size [300 80]
Layout \"A\"
  set tcp.size [200 60]
  set tcp.mute [1 2 20 20]
  Layout \"150%_A\" \"150\"
    set tcp.size [300 90]
  EndLayout
EndLayout
set shared 1
";

fn value(program: &Program, layout: Option<&str>, name: &str) -> Option<f32> {
    program
        .evaluate(layout, &Env::new())
        .get(name)
        .map(|v| v[0])
}

#[test]
fn layout_runs_only_when_selected() {
    let program = Program::parse(NESTED);
    assert_eq!(value(&program, None, "tcp.size"), Some(300.));
    assert_eq!(value(&program, None, "tcp.mute"), None);
    assert_eq!(value(&program, Some("A"), "tcp.size"), Some(200.));
    assert_eq!(value(&program, Some("A"), "shared"), Some(1.));
}

#[test]
fn nested_layout_inherits_its_parent() {
    let program = Program::parse(NESTED);
    assert_eq!(value(&program, Some("150%_A"), "tcp.size"), Some(300.));
    assert_eq!(value(&program, Some("150%_A"), "tcp.mute"), Some(1.));
}

#[test]
fn layouts_list_names_with_image_folders() {
    let program = Program::parse(&format!("{NESTED}Layout \"A\"\nset mcp.size 1\nEndLayout"));
    let found: Vec<_> = program
        .layouts()
        .iter()
        .map(|l| (l.name.as_str(), l.images.as_deref()))
        .collect();
    assert_eq!(found, [("A", None), ("150%_A", Some("150"))]);
    assert_eq!(value(&program, Some("A"), "mcp.size"), Some(1.));
}

#[test]
fn parameters_declared_inside_macros_are_found() {
    let program = Program::parse(
        "macro indexParams desc val min max idx\ndefine_parameter param##idx desc val min max\nendmacro\n\
         indexParams 'A_tcp_indent' 5 1 7 2\ndefine_parameter hide_mute 'Hide Mute' 0 0 1\n\
         define_parameter 'defaultV6' 'defaultV6_version' 1",
    );
    let found: Vec<_> = program
        .params()
        .iter()
        .map(|p| {
            (
                p.name.as_str(),
                p.description.as_str(),
                p.default,
                p.min,
                p.max,
            )
        })
        .collect();
    assert_eq!(
        found,
        [
            ("param2", "A_tcp_indent", 5., Some(1.), Some(7.)),
            ("hide_mute", "Hide Mute", 0., Some(0.), Some(1.)),
            ("defaultV6", "defaultV6_version", 1., None, None),
        ]
    );
}

#[test]
fn parameter_default_applies_until_overridden() {
    let program =
        Program::parse("define_parameter hide 'Hide' 1 0 1\nset tcp.mute hide==1 [0] [5]");
    let mute = |env: &Env| program.evaluate(None, env).get("tcp.mute").unwrap()[0];
    assert_eq!(mute(&Env::new()), 0.);
    assert_eq!(mute(&Env::new().with("hide", 0.)), 5.);
}

#[test]
fn globals_are_read_outside_layouts_only() {
    let program = Program::parse(
        "version 7.0\ntcp_vol_zeroline FF00FF00\nmcp_min_height 230\nLayout \"A\"\nmcp_min_height 1\nEndLayout",
    );
    assert_eq!(program.global_number("version"), Some(7.0));
    assert_eq!(program.global_number("MCP_MIN_HEIGHT"), Some(230.0));
    assert_eq!(
        program.global("tcp_vol_zeroline"),
        Some(&["FF00FF00".to_string()][..])
    );
    assert_eq!(program.global("set"), None);
}

#[test]
fn dpi_rules_are_collected() {
    let program = Program::parse(
        "misc_dpi_translate 134 150\nmisc_dpi_translate 174 200\nlayout_dpi_translate '' 1.34 '150%_A'",
    );
    assert_eq!(program.image_folder_for_scale(1.0), None);
    assert_eq!(program.image_folder_for_scale(1.5), Some("150"));
    assert_eq!(program.image_folder_for_scale(2.0), Some("200"));
    assert_eq!(program.layout_for_scale("", 1.5), Some("150%_A"));
    assert_eq!(program.layout_for_scale("", 1.0), None);
}

#[test]
fn custom_elements_keep_empty_arguments_in_place() {
    let program = Program::parse(
        "custom tcp.custom.div\ncustom tcp.custom.pin '' 0 '' 'tcp_pinned'\ncustom tcp.custom.lanes 'Lanes' 42430 'Toggle'",
    );
    let pin = program.custom("tcp.custom.pin").unwrap();
    assert_eq!(
        (
            pin.label.as_str(),
            pin.command.as_str(),
            pin.image.as_deref()
        ),
        ("", "0", Some("tcp_pinned"))
    );
    let lanes = program.custom("tcp.custom.lanes").unwrap();
    assert_eq!(
        (
            lanes.label.as_str(),
            lanes.command.as_str(),
            lanes.image.as_deref()
        ),
        ("Lanes", "42430", None)
    );
    assert!(program.custom("tcp.custom.div").unwrap().image.is_none());
}

#[test]
fn unbalanced_blocks_are_reported_with_line() {
    let extra_end = Program::parse("set a 1\nEndLayout\nset b 2");
    assert_eq!(extra_end.diagnostics()[0].line, 2);
    assert_eq!(value(&extra_end, None, "b"), Some(2.));
    let missing_end = Program::parse("Layout \"A\"\nset a 1");
    assert_eq!(missing_end.diagnostics()[0].line, 1);
    assert_eq!(value(&missing_end, Some("A"), "a"), Some(1.));
}

#[test]
fn one_program_serves_many_sizes() {
    let program = Program::parse("set tcp.mute h<36 [0] [240 8 24 24 1 0 1 0]");
    for (height, expected) in [(20., 0.), (35.9, 0.), (36., 240.), (200., 240.)] {
        let out = program.evaluate(None, &Env::new().with("h", height));
        assert_eq!(out.get("tcp.mute").unwrap()[0], expected, "h={height}");
    }
}

#[test]
fn reaper_environment_describes_a_plain_track() {
    let env = Env::reaper(300., 80.);
    let out =
        Program::parse("set a [w h recarm Scale trans_flags reaper_version]").evaluate(None, &env);
    let a = out.get("a").unwrap();
    assert_eq!(a[..5], [300., 80., 0., 1., 0.]);
    assert!(a[5] >= 700.);
}
