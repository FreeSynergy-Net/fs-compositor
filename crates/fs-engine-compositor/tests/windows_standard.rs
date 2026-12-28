//! Rows of the standard lines: `standard-program` of a description is the program menu of the registry, today with the line Quit, which
//! hands the word of the shell to the sink; the texts come from the messages of the description and fall back to the shared texts the host
//! hands in; `standard-help` has no line yet and shows nothing.
//!
//! Pattern: Example-based rows over the window table and the fakes of the ports.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod windows_support;

use std::fmt::Write;

use fs_core_engine_contract::{
    BlockName, Gesture, KeyName, Node, Point, RawInput, SlotName, SlotValue,
};
use fs_engine_compositor::windows::{ActionTarget, CompositorLimits, InputOutcome};
use fs_engine_compositor_contract::{Engine, EngineCode};
use windows_support::{Fakes, code, fakes_described, frontend, person, read_text, request};

fn description(extra: &str) -> String {
    format!(
        r#"
schema = 4
kind = "frontend"
id = "standard"
extends = "net.freesynergy.Tasks"
title = "std-title"
source = [{{ elem = "source:1", n = 1, contract = "tasks@>=0.0.1, <0.2.0", type = "Task", scope = "all" }}]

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
fn the_program_menu_has_a_quit_line_with_the_shared_text_and_its_shortcut() {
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
fn a_description_cannot_word_a_standard_line_as_something_else() {
    let fake = setup(
        r#"
[[message]]
elem = "message:quit"
key = "shell-quit"
lang = "en"
text = "Save"

[[message]]
elem = "message:program"
key = "shell-menu-program"
lang = "en"
text = "Files"
"#,
    );
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (x, y) = center(&entries(&fake)[0]);
    view.input(window, press(x, y)).unwrap();
    assert_eq!(
        labels(&fake),
        ["Program", "Quit"],
        "the labels of the standard lines are the shared pack's, whatever the description's messages say"
    );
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
        InputOutcome::HandedOff(request) => {
            assert_eq!(request.word().as_str(), "app.quit");
            assert!(matches!(
                request.target,
                ActionTarget::Command { source: 1, .. }
            ));
        }
        other => panic!("the line is a command like any other, got {other:?}"),
    }
    assert_eq!(fake.sink.handed().len(), 1, "it was handed off");
    assert!(
        view.input(window, key("ctrl-w")).is_ok(),
        "the window is still open: the line did not close it"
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

#[test]
fn a_menu_with_more_entries_than_the_bar_holds_still_opens_and_draws_fewer() {
    let mut many = String::new();
    for n in 0..400 {
        write!(many, "[[menu]]\nelem = \"menu:m{n}\"\nkind = \"menu\"\n").unwrap();
    }
    let fake = setup(&many);
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    view.open(request(&anna)).expect("the window opens");
    // the program menu and the 400 entries are 401 lines; the bar draws only those that have room
    let drawn = entries(&fake).len();
    assert!(drawn > 0 && drawn < 401);
}
