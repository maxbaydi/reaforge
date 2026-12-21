//! Выражения и команды языка WALTER.
//!
//! Основа — тесты интерпретатора FastTrackStudio, дополненные правилами из
//! <https://www.reaper.fm/sdk/walter/walter.php>.

use walter::{Env, Output, Program};

fn eval_in(source: &str, env: &Env) -> Output {
    Program::parse(source).evaluate(None, env)
}

fn eval(source: &str) -> Output {
    eval_in(source, &Env::new().with("w", 100.0).with("h", 200.0))
}

fn first(output: &Output, name: &str) -> f32 {
    output
        .get(name)
        .unwrap_or_else(|| panic!("{name} не задан"))[0]
}

#[test]
fn list_pads_with_zeroes_and_scalar_fills_every_slot() {
    let out = eval("set tcp.mute [10]\nset a 1.5");
    assert_eq!(out.get("tcp.mute"), Some([10., 0., 0., 0., 0., 0., 0., 0.]));
    assert_eq!(out.get("a"), Some([1.5; 8]));
}

#[test]
fn bare_name_in_list_uses_slot_index() {
    let out = eval("set tmp [1 2 3 4]\nset foo [0 0 tmp tmp]\nset one [5]\nset bar [one one]");
    assert_eq!(out.get("foo").unwrap()[..4], [0., 0., 3., 4.]);
    assert_eq!(out.get("bar").unwrap()[..2], [5., 0.]);
}

#[test]
fn index_reads_by_number_and_by_slot_name() {
    let out = eval("set tmp [1 2 3 4 5 6 7 8]\nset a [tmp{w} tmp{1} tmp{bs}]");
    assert_eq!(out.get("a").unwrap()[..3], [3., 2., 8.]);
}

#[test]
fn at_places_value_into_one_slot() {
    let out = eval("set tmp [1 2 3 4]\nset a 1.5@w\nset b tmp@h\nset c tmp{x}@h");
    assert_eq!(out.get("a").unwrap()[..4], [0., 0., 1.5, 0.]);
    // `coordlist@h` — сокращение от `coordlist{h}@h`.
    assert_eq!(out.get("b").unwrap()[..4], [0., 0., 0., 4.]);
    assert_eq!(out.get("c").unwrap()[..4], [0., 0., 0., 1.]);
}

#[test]
fn condition_picks_branch_and_keeps_current_without_else() {
    assert_eq!(first(&eval("set v [5]\nset v w<100 [0]"), "v"), 5.0);
    assert_eq!(first(&eval("set v w<200 [1] [2]"), "v"), 1.0);
    assert_eq!(first(&eval("set v w<50 [1] w<150 [2] [3]"), "v"), 2.0);
    assert_eq!(first(&eval("set v [7]\nset v w<200 . [9]"), "v"), 7.0);
}

#[test]
fn nested_conditions_are_binary() {
    let program = Program::parse("set s w>=230 h<40 [1] [2] [3]");
    let at = |w, h| {
        first(
            &program.evaluate(None, &Env::new().with("w", w).with("h", h)),
            "s",
        )
    };
    assert_eq!((at(300., 30.), at(300., 100.), at(100., 30.)), (1., 2., 3.));
}

#[test]
fn every_comparison_works() {
    for (condition, expected) in [
        ("w<100", 2.),
        ("w<=100", 1.),
        ("w>100", 2.),
        ("w>=100", 1.),
        ("w==100", 1.),
        ("w!=100", 2.),
        ("?w", 1.),
        ("!w", 2.),
        ("21&31", 1.),
        ("21&8", 2.),
    ] {
        assert_eq!(
            first(&eval(&format!("set a {condition} 1 2")), "a"),
            expected,
            "{condition}"
        );
    }
}

#[test]
fn arithmetic_is_prefix_and_by_slot() {
    let out = eval("set a + [1 2 3] [10 20 30]\nset s 2\nset b * s [1 2 3]\nset c * [2] [1 2]");
    assert_eq!(out.get("a").unwrap()[..3], [11., 22., 33.]);
    assert_eq!(out.get("b").unwrap()[..3], [2., 4., 6.]);
    assert_eq!(out.get("c").unwrap()[..2], [2., 0.]);
    assert_eq!(first(&eval("set a - 10 * 2 3"), "a"), 4.0);
    assert_eq!(first(&eval("set a / 1 0"), "a"), 0.0);
}

#[test]
fn weighted_sum_and_shifted_product_accept_variables() {
    let out = eval("set k 3\nset a +:2:k [1] [10]\nset b *:1:k [1] [2]");
    assert_eq!(first(&out, "a"), 32.0);
    assert_eq!(first(&out, "b"), 10.0);
}

#[test]
fn def_replaces_tokens_below_it() {
    let out = eval("def pair 10 20\ndef big w>50 [1] [2]\nset a [0 0 pair]\nset b big");
    assert_eq!(out.get("a").unwrap()[..4], [0., 0., 10., 20.]);
    assert_eq!(first(&out, "b"), 1.0);
}

#[test]
fn macro_substitutes_whole_words_and_joins_names() {
    let out = eval(
        "macro setall dest src\nset dest [src src]\nset master.##dest src{0}==1 [7] [8]\nendmacro\n\
         macro twice d\nsetall d 1\nendmacro\ntwice tcp.mute",
    );
    assert_eq!(out.get("tcp.mute").unwrap()[..2], [1., 1.]);
    assert!(out.get("master.tcp.mute").is_some());
}

#[test]
fn recursive_macro_stops_and_is_reported() {
    let program = Program::parse("macro loop a\nset x a\nloop a\nendmacro\nloop 1");
    assert!(!program.diagnostics().is_empty());
}

#[test]
fn comments_and_continuations() {
    let out = eval("set a w<50 [1] \\ \n w<150 [2] \\\n [3] ; комментарий\n; set a [9]");
    assert_eq!(first(&out, "a"), 2.0);
}

#[test]
fn clear_removes_by_name_and_by_mask() {
    let out = eval("set tcp.mute 1\nset tcp.solo 2\nset mcp.mute 3\nclear tcp.*\nset x 1\nclear x");
    assert_eq!(
        (out.get("tcp.mute"), out.get("tcp.solo"), out.get("x")),
        (None, None, None)
    );
    assert_eq!(first(&out, "mcp.mute"), 3.0);
}

#[test]
fn stray_bracket_keeps_current_value() {
    // Опечатка `name{3}]==0` встречается в изданных темах.
    let out = eval("set a [1 2]\nset a w<50 junk{3}]==0 [9]");
    assert_eq!(out.get("a").unwrap()[..2], [1., 2.]);
}

#[test]
fn unknown_names_read_as_zero_and_words_are_not_numbers() {
    let out = eval_in("set a [nothing inf nan]", &Env::new().with("inf", 3.0));
    assert_eq!(out.get("a").unwrap()[..3], [0., 3., 0.]);
}

#[test]
fn front_keeps_order() {
    let out = eval("front tcp.solo tcp.volume\nfront tcp.mute");
    assert_eq!(
        out.fronts().collect::<Vec<_>>(),
        ["tcp.solo", "tcp.volume", "tcp.mute"]
    );
}

#[test]
fn assignment_order_lists_each_name_once() {
    let out = eval("set b 1\nset a 1\nset b 2");
    assert_eq!(out.assigned().collect::<Vec<_>>(), ["b", "a"]);
}

#[test]
fn macro_argument_number_can_be_indexed() {
    // `scale{0}==1` после вызова `draw 1.0` превращается в `1.0{0}==1`.
    let out = eval("macro draw scale\nset a scale{0}==1 [3] [9]\nendmacro\ndraw 1.0");
    assert_eq!(first(&out, "a"), 3.0);
}

#[test]
fn missing_macro_argument_reads_as_zero_in_its_place() {
    let out = eval("macro draw scale\nset a [1 scale 3]\nset b * scale [5]\nendmacro\ndraw");
    assert_eq!(out.get("a").unwrap()[..3], [1., 0., 3.]);
    assert_eq!(first(&out, "b"), 0.0);
}

#[test]
fn question_mark_wins_over_comparison() {
    // `?tinted` после подстановки `tinted{0}==1` спрашивает «не ноль ли tinted».
    let env = Env::new().with("tinted", 5.0);
    let out = eval_in("set a ?tinted{0}==1 [1] [2]", &env);
    assert_eq!(first(&out, "a"), 1.0);
}
