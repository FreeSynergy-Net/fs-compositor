//! Rows of the standard lines: `standard-program` of a description is the program menu of the registry, today with the line Quit, which
//! closes the window (the compositor's own word, no source behind it); the texts come from the messages of the description and fall
//! back to the English text of the registry; `standard-help` has no line yet and shows nothing.
//!
//! Pattern: Example-based rows over the window table and the fakes of the ports.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod windows_support;

use fs_core_compositor::windows::{ActionTarget, CompositorLimits, InputOutcome};
use fs_core_compositor_contract::{Engine, EngineCode};
use fs_core_engine_contract::{
    BlockName, Gesture, KeyName, Node, Point, RawInput, SlotName, SlotValue,
};
use windows_support::{Fakes, code, fakes_described, frontend, person, read_text, request};

fn description(extra: &str) -> String {
    format!(
        r#"
schema = 4
kind = "frontend"
id = "standard"
extends = "net.freesynergy.Tasks"
title = "std-title"

[[menu]]
elem = "menu:0"
kind = "standard-program"

[[menu]]
elem = "menu:9"
kind = "standard-help"

[[page]]
elem = "page:main"
page = "main"
frame = "app-window"
navigation = "single"

[[page.place]]
elem = "block:main/note"
at = "note"
block = "text"

[[message]]
elem = "message:title"
key = "std-title"
lang = "en"
text = "Standard"
{extra}
"#
    )
}

fn setup(extra: &str) -> Fakes {
    fakes_described(
        CompositorLimits::standard(),
        vec![(frontend(), read_text(&description(extra)))],
    )
}

fn entries(fake: &Fakes) -> Vec<Node> {
    fn walk(node: &Node, out: &mut Vec<Node>) {
        out.push(node.clone());
        node.children.iter().for_each(|child| walk(child, out));
    }
    let scene = fake.engine.drawn().last().cloned().expect("a scene");
    let mut all = Vec::new();
    walk(&scene.root, &mut all);
    let wanted = BlockName::parse("menu-entry").unwrap();
    all.into_iter().filter(|n| n.block == wanted).collect()
}

fn text(node: &Node, slot: &str) -> Option<String> {
    let wanted = SlotName::parse(slot).unwrap();
    node.slots
        .iter()
        .find(|s| s.name == wanted)
        .and_then(|s| match &s.value {
            SlotValue::Text(t) => Some(t.as_str().to_owned()),
            _ => None,
        })
}

fn labels(fake: &Fakes) -> Vec<String> {
    entries(fake)
        .iter()
        .map(|n| text(n, "label").unwrap_or_default())
        .collect()
}

fn center(node: &Node) -> (i32, i32) {
    let g = &node.geometry;
    (
        g.x() + i32::try_from(g.width() / 2).unwrap(),
        g.y() + i32::try_from(g.height() / 2).unwrap(),
    )
}

fn press(x: i32, y: i32) -> RawInput {
    RawInput {
        position: Some(Point { x, y }),
        gesture: Gesture::Press(Point { x, y }),
    }
}

fn key(word: &str) -> RawInput {
    RawInput {
        position: None,
        gesture: Gesture::Key {
            key: KeyName::parse(word).unwrap(),
            repeat: false,
        },
    }
}

#[test]
fn the_program_menu_has_a_quit_line_with_english_text_and_its_shortcut() {
    let fake = setup("");
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    assert_eq!(
        labels(&fake),
        ["Program"],
        "standard-help has no line yet and shows nothing"
    );
    let (x, y) = center(&entries(&fake)[0]);
    view.input(window, press(x, y)).unwrap();
    assert_eq!(labels(&fake), ["Program", "Quit"]);
    assert_eq!(
        text(&entries(&fake)[1], "shortcut").as_deref(),
        Some("Primary+Q")
    );
}

#[test]
fn a_press_on_quit_closes_the_window() {
    let fake = setup("");
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (x, y) = center(&entries(&fake)[0]);
    view.input(window, press(x, y)).unwrap();
    let (qx, qy) = center(&entries(&fake)[1]);
    match view.input(window, press(qx, qy)).unwrap() {
        InputOutcome::HandedOff(request) => {
            assert!(
                matches!(request.target, ActionTarget::Word { .. }),
                "{request:?}"
            );
            assert_eq!(request.word().as_str(), "app.quit");
        }
        other => panic!("the word of the shell is handed to the sink, got {other:?}"),
    }
    assert_eq!(
        code(view.input(window, key("ctrl-q")).map(|_| ())),
        EngineCode::WindowUnknown,
        "the window is gone"
    );
    assert_eq!(
        fake.draw.log().forgotten.len(),
        1,
        "its surface is forgotten"
    );
}

#[test]
fn the_shortcut_quits_with_the_menu_closed() {
    let fake = setup("");
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    assert!(matches!(
        view.input(window, key("ctrl-q")).unwrap(),
        InputOutcome::HandedOff(_)
    ));
    assert_eq!(
        code(view.input(window, key("ctrl-q")).map(|_| ())),
        EngineCode::WindowUnknown
    );
}

#[test]
fn the_description_may_word_the_standard_lines_in_its_own_language() {
    let fake = setup(
        r#"
[[message]]
elem = "message:quit"
key = "shell-quit"
lang = "en"
text = "Beenden"

[[message]]
elem = "message:program"
key = "shell-menu-program"
lang = "en"
text = "Programm"
"#,
    );
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (x, y) = center(&entries(&fake)[0]);
    view.input(window, press(x, y)).unwrap();
    assert_eq!(labels(&fake), ["Programm", "Beenden"]);
}

#[test]
fn a_line_of_the_description_with_the_word_of_quit_is_not_the_quit_of_the_shell() {
    let fake = setup(
        r#"
[[menu]]
elem = "menu:7"
kind = "command"
label = "std-title"
source = 1
command = "app.quit"
"#,
    );
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    // the bar holds the program menu and the line of the description
    let (x, y) = center(&entries(&fake)[1]);
    match view.input(window, press(x, y)).unwrap() {
        InputOutcome::HandedOff(request) => assert_eq!(request.word().as_str(), "app.quit"),
        other => panic!("the line is a command like any other, got {other:?}"),
    }
    assert_eq!(fake.sink.handed().len(), 1, "it was handed off");
    assert!(
        view.input(window, key("ctrl-w")).is_ok(),
        "the window is still open: the line did not close it"
    );
}

#[test]
fn the_compositor_closes_a_window_only_when_the_sink_answers_so() {
    // a line of the description's own with the word of quit is a command of a source: the sink answers Done, the window stays
    let fake = setup(
        r#"
[[menu]]
elem = "menu:7"
kind = "command"
label = "std-title"
source = 1
command = "app.quit"
key = "Ctrl+W"
"#,
    );
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    match view.input(window, key("ctrl-w")).unwrap() {
        InputOutcome::HandedOff(request) => {
            assert!(matches!(
                request.target,
                ActionTarget::Command { source: 1, .. }
            ));
        }
        other => panic!("a hand-off was expected, got {other:?}"),
    }
    assert!(
        view.input(window, key("ctrl-w")).is_ok(),
        "the window is still open"
    );
}

#[test]
fn the_word_of_the_shell_carries_its_module_and_the_human_only_flag() {
    let fake = setup("");
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    view.input(window, key("ctrl-q")).unwrap();
    let handed = fake.sink.handed();
    match &handed[0].request.target {
        ActionTarget::Word { module, word } => {
            assert_eq!(module.as_str(), "shell");
            assert!(word.human_only());
        }
        other => panic!("a word of the shell was expected, got {other:?}"),
    }
}

#[test]
fn a_line_with_a_word_of_the_shell_that_the_table_does_not_declare_is_refused_at_compose() {
    let fake = setup(
        r#"
[[menu]]
elem = "menu:7"
kind = "command"
label = "std-title"
source = 1
command = "app.format-disk"
"#,
    );
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let refused = view.open(request(&anna)).map(|_| ());
    assert_eq!(code(refused), EngineCode::ComposeFailed);
}
