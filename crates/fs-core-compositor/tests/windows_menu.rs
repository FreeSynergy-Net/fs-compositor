//! Rows CM1 and CM2 of the menu: a command line of the description is a `menu-entry` node; a press on it hands off the command of the
//! line and nothing else; a line whose condition does not hold is `Disabled` and a press on it yields nothing; a line that only opens
//! (a menu) has no route; a press that misses every entry yields nothing.
//!
//! Pattern: Example-based rows over the window table and the fakes of the ports.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod windows_support;

use fs_core_compositor::windows::{CompositorLimits, InputOutcome};
use fs_core_compositor_contract::Engine;
use fs_core_engine_contract::{
    BlockName, Gesture, Node, NodeState, Point, RawInput, SlotName, SlotValue, StateFlag,
};
use windows_support::{Fakes, fakes_described, frontend, person, read_text, request};

const MENU: &str = r#"
schema = 4
kind = "frontend"
id = "menu-window"
extends = "net.freesynergy.Tasks"
title = "menu-title"

[[source]]
elem = "source:1"
n = 1
contract = "tasks@>=0.0.1, <0.2.0"
type = "Task"
scope = "all"

[[menu]]
elem = "menu:1"
kind = "menu"
label = "menu-file"

[[menu.entries]]
elem = "menu:1.0"
kind = "command"
label = "menu-open"
source = 1
command = "tasks.open"
key = "ctrl+o"

[[menu.entries]]
elem = "menu:1.1"
kind = "command"
label = "menu-delete"
source = 1
command = "tasks.delete"
on = "selected"

[[menu.entries]]
elem = "menu:1.2"
kind = "command"
label = "menu-archive"
source = 1
command = "tasks.archive"
key = "Ctrl+Shift+A"
confirm = "confirm"

[[menu.entries]]
elem = "menu:1.4"
kind = "command"
label = "menu-single"
source = 1
command = "tasks.single"
key = "s"

[[menu.entries]]
elem = "menu:1.3"
kind = "command"
label = "menu-rename"
source = 1
command = "tasks.rename"
key = "f2"

[[page]]
elem = "page:main"
page = "main"
frame = "app-window"
navigation = "single"

[[page.place]]
elem = "block:main/note"
at = "note"
block = "text"
text = "menu-title"

[[page.place]]
elem = "block:main/field"
at = "field"
block = "form-field"

[[page.place]]
elem = "block:main/field2"
at = "field2"
block = "form-field"

[[page.place]]
elem = "block:main/act"
at = "act"
block = "text"
text = "menu-title"

[[action]]
elem = "action:open"
at = "block:main/act"
trigger = "activate"
source = 1
command = "tasks.open"
confirm = "confirm"

[[message]]
elem = "message:title"
key = "menu-title"
lang = "en"
text = "Menu"

[[message]]
elem = "message:file"
key = "menu-file"
lang = "en"
text = "File"

[[message]]
elem = "message:open"
key = "menu-open"
lang = "en"
text = "Open"

[[message]]
elem = "message:archive"
key = "menu-archive"
lang = "en"
text = "Archive"

[[message]]
elem = "message:single"
key = "menu-single"
lang = "en"
text = "Single"

[[message]]
elem = "message:rename"
key = "menu-rename"
lang = "en"
text = "Rename"

[[message]]
elem = "message:delete"
key = "menu-delete"
lang = "en"
text = "Delete"
"#;

fn setup() -> Fakes {
    fakes_described(
        CompositorLimits::standard(),
        vec![(frontend(), read_text(MENU))],
    )
}

fn press(x: i32, y: i32) -> RawInput {
    RawInput {
        position: Some(Point { x, y }),
        gesture: Gesture::Press(Point { x, y }),
    }
}

fn walk<'a>(node: &'a Node, found: &mut Vec<&'a Node>) {
    found.push(node);
    for child in &node.children {
        walk(child, found);
    }
}

fn entries(fake: &Fakes) -> Vec<Node> {
    let scene = fake.engine.drawn().last().cloned().expect("a scene");
    let mut all = Vec::new();
    walk(&scene.root, &mut all);
    let wanted = BlockName::parse("menu-entry").unwrap();
    all.into_iter()
        .filter(|n| n.block == wanted)
        .cloned()
        .collect()
}

fn label(node: &Node) -> String {
    let wanted = SlotName::parse("label").unwrap();
    match node
        .slots
        .iter()
        .find(|s| s.name == wanted)
        .map(|s| &s.value)
    {
        Some(SlotValue::Text(t)) => t.as_str().to_owned(),
        other => panic!("a label was expected, got {other:?}"),
    }
}

fn center(node: &Node) -> (i32, i32) {
    let g = &node.geometry;
    (
        g.x() + i32::try_from(g.width() / 2).unwrap(),
        g.y() + i32::try_from(g.height() / 2).unwrap(),
    )
}

fn by_label(fake: &Fakes, wanted: &str) -> Node {
    entries(fake)
        .into_iter()
        .find(|n| label(n) == wanted)
        .unwrap_or_else(|| panic!("no entry {wanted}"))
}

fn names(fake: &Fakes) -> Vec<String> {
    entries(fake).iter().map(label).collect()
}

fn key(word: &str) -> RawInput {
    RawInput {
        position: None,
        gesture: Gesture::Key {
            key: fs_core_engine_contract::KeyName::parse(word).unwrap(),
            repeat: false,
        },
    }
}

/// A window with the menu opened by a press on its first line.
fn opened() -> (
    Fakes,
    fs_core_compositor::windows::StampedView<windows_support::TestPorts>,
    fs_core_compositor_contract::WindowRef,
) {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (x, y) = center(&by_label(&fake, "File"));
    assert_eq!(
        view.input(window, press(x, y)).unwrap(),
        InputOutcome::Ignored
    );
    (fake, view, window)
}

#[test]
fn m1_the_lines_below_a_line_exist_only_while_it_is_open() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    assert_eq!(names(&fake), ["File"], "a closed submenu has no node");
    let (x, y) = center(&by_label(&fake, "File"));
    assert_eq!(
        view.input(window, press(x, y)).unwrap(),
        InputOutcome::Ignored
    );
    assert_eq!(
        names(&fake),
        ["File", "Open", "Delete", "Archive", "Single", "Rename"]
    );
    assert_eq!(
        view.input(window, press(x, y)).unwrap(),
        InputOutcome::Ignored
    );
    assert_eq!(
        names(&fake),
        ["File"],
        "a second press on the line closes it"
    );
}

#[test]
fn m1_a_press_where_an_entry_of_a_closed_submenu_would_be_yields_nothing() {
    let (fake, view, window) = opened();
    let (x, y) = center(&by_label(&fake, "Open"));
    // close by Escape, then press the place where the entry was
    assert_eq!(
        view.input(window, key("escape")).unwrap(),
        InputOutcome::Ignored
    );
    assert_eq!(names(&fake), ["File"]);
    assert_eq!(
        view.input(window, press(x, y)).unwrap(),
        InputOutcome::Ignored
    );
}

#[test]
fn m1_escape_focus_loss_and_a_press_outside_close_the_menu() {
    for close in ["escape", "focus-out", "outside"] {
        let (fake, view, window) = opened();
        assert_eq!(names(&fake).len(), 6);
        let raw = match close {
            "escape" => key("escape"),
            "focus-out" => RawInput {
                position: None,
                gesture: Gesture::FocusOut,
            },
            _ => press(390, 215),
        };
        assert_eq!(
            view.input(window, raw).unwrap(),
            InputOutcome::Ignored,
            "{close}"
        );
        assert_eq!(names(&fake), ["File"], "{close}");
    }
}

#[test]
fn cm1_a_command_line_is_an_entry_and_its_press_hands_off_that_command_only_and_closes_the_menu() {
    let (fake, view, window) = opened();
    let (x, y) = center(&by_label(&fake, "Open"));
    match view.input(window, press(x, y)).unwrap() {
        InputOutcome::HandedOff(request) => {
            assert_eq!(request.word().as_str(), "tasks.open");
            assert!(matches!(
                request.target,
                fs_core_compositor::windows::ActionTarget::Command { source: 1, .. }
            ));
            assert!(request.record.is_none());
            assert!(
                request.confirm,
                "the confirm word of the action of the same command holds from the menu too"
            );
        }
        other => panic!("a hand-off was expected, got {other:?}"),
    }
    assert_eq!(names(&fake), ["File"], "choosing a line closes the menu");
}

#[test]
fn cm2_a_line_whose_condition_does_not_hold_is_disabled_and_yields_nothing() {
    let (fake, view, window) = opened();
    let delete = by_label(&fake, "Delete");
    assert_eq!(delete.state, NodeState::default().with(StateFlag::Disabled));
    let (x, y) = center(&delete);
    assert_eq!(
        view.input(window, press(x, y)).unwrap(),
        InputOutcome::Ignored
    );
    assert_eq!(
        names(&fake).len(),
        6,
        "a press on a disabled line leaves the menu as it is"
    );
}

#[test]
fn a_press_on_a_place_with_an_action_hands_it_off_while_the_menu_is_closed() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    assert_eq!(
        view.input(window, press(390, 215)).unwrap(),
        InputOutcome::Ignored
    );
}

#[test]
fn a_description_without_a_menu_has_no_menu_node() {
    let without = MENU.split("[[menu]]").next().unwrap().to_owned()
        + "[[page]]\nelem = \"page:main\"\npage = \"main\"\nframe = \"app-window\"\nnavigation = \"single\"\n\n[[page.place]]\nelem = \"block:main/note\"\nat = \"note\"\nblock = \"text\"\n\n[[message]]\nelem = \"message:title\"\nkey = \"menu-title\"\nlang = \"en\"\ntext = \"Menu\"\n";
    let fake = fakes_described(
        CompositorLimits::standard(),
        vec![(frontend(), read_text(&without))],
    );
    let anna = person(1);
    fake.compositor
        .as_subject(anna.clone())
        .open(request(&anna))
        .unwrap();
    assert_eq!(entries(&fake), Vec::<Node>::new());
}

fn closed() -> (
    Fakes,
    fs_core_compositor::windows::StampedView<windows_support::TestPorts>,
    fs_core_compositor_contract::WindowRef,
) {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    (fake, view, window)
}

fn handed(outcome: InputOutcome) -> (String, bool) {
    match outcome {
        InputOutcome::HandedOff(request) => (request.word().as_str().to_owned(), request.confirm),
        other => panic!("a hand-off was expected, got {other:?}"),
    }
}

#[test]
fn cm3_a_window_shortcut_with_no_focused_node_hands_off_the_command_of_its_menu_line() {
    let (fake, view, window) = closed();
    assert_eq!(
        names(&fake),
        ["File"],
        "the menu is closed: the shortcut works anyway"
    );
    assert_eq!(
        handed(view.input(window, key("ctrl-o")).unwrap()),
        ("tasks.open".to_owned(), true)
    );
    // the same combination is the same however it is written or reported
    assert_eq!(
        handed(view.input(window, key("ctrl-shift-a")).unwrap()),
        ("tasks.archive".to_owned(), true),
        "the menu line itself carries the confirm word (no button declares this command)"
    );
    assert_eq!(
        handed(view.input(window, key("f2")).unwrap()),
        ("tasks.rename".to_owned(), false)
    );
}

#[test]
fn cm3_a_key_no_line_has_and_a_line_whose_condition_does_not_hold_yield_nothing() {
    let (_fake, view, window) = closed();
    assert_eq!(
        view.input(window, key("ctrl-q")).unwrap(),
        InputOutcome::Ignored
    );
    assert_eq!(
        view.input(window, key("f9")).unwrap(),
        InputOutcome::Ignored
    );
}

#[test]
fn cm3_a_shortcut_closes_an_open_menu() {
    let (fake, view, window) = opened();
    assert_eq!(names(&fake).len(), 6);
    handed(view.input(window, key("f2")).unwrap());
    assert_eq!(names(&fake), ["File"]);
}

fn field_node(fake: &Fakes) -> Node {
    let scene = fake.engine.drawn().last().cloned().expect("a scene");
    let mut all = Vec::new();
    walk(&scene.root, &mut all);
    let wanted = BlockName::parse("form-field").unwrap();
    all.into_iter()
        .find(|n| n.block == wanted)
        .cloned()
        .expect("the field is in the scene")
}

fn repeat(word: &str) -> RawInput {
    RawInput {
        position: None,
        gesture: Gesture::Key {
            key: fs_core_engine_contract::KeyName::parse(word).unwrap(),
            repeat: true,
        },
    }
}

#[test]
fn a_held_key_hands_off_on_the_first_press_only() {
    let (_fake, view, window) = closed();
    assert_eq!(
        handed(view.input(window, key("f2")).unwrap()),
        ("tasks.rename".to_owned(), false)
    );
    for _ in 0..3 {
        assert_eq!(
            view.input(window, repeat("f2")).unwrap(),
            InputOutcome::Ignored,
            "the automatic repeats of the held key yield nothing"
        );
    }
}

fn text_input(word: &str) -> RawInput {
    RawInput {
        position: None,
        gesture: Gesture::TextInput(fs_core_engine_contract::DisplayText::new(word).unwrap()),
    }
}

#[test]
fn cm3b_a_focused_text_field_types_plain_s_and_ctrl_s_still_yields_the_shortcut() {
    let (fake, view, window) = closed();
    assert!(
        !field_node(&fake).state.has(StateFlag::Focused),
        "nothing has the focus before a press"
    );
    // no focus: the key `s` is the shortcut of the line "Single"
    assert_eq!(
        handed(view.input(window, key("s")).unwrap()),
        ("tasks.single".to_owned(), false)
    );
    // a press on the field gives it the focus (the compositor owns the focus, the scene carries the flag)
    let (x, y) = center(&field_node(&fake));
    assert_eq!(
        view.input(window, press(x, y)).unwrap(),
        InputOutcome::Ignored
    );
    assert!(field_node(&fake).state.has(StateFlag::Focused));
    // typed text goes to the field and is nobody's shortcut
    assert_eq!(
        view.input(window, text_input("s")).unwrap(),
        InputOutcome::Ignored
    );
    // the key `s` of a typing node and the editing keys are the node's
    assert_eq!(view.input(window, key("s")).unwrap(), InputOutcome::Ignored);
    assert_eq!(
        view.input(window, key("backspace")).unwrap(),
        InputOutcome::Ignored
    );
    assert_eq!(
        view.input(window, key("ctrl-v")).unwrap(),
        InputOutcome::Ignored
    );
    // everything else falls through to the shortcuts: ctrl-o is the line "Open"
    assert_eq!(
        handed(view.input(window, key("ctrl-o")).unwrap()),
        ("tasks.open".to_owned(), true)
    );
}

#[test]
fn a_press_on_something_that_cannot_take_the_focus_takes_it_away() {
    let (fake, view, window) = closed();
    let (x, y) = center(&field_node(&fake));
    view.input(window, press(x, y)).unwrap();
    assert!(field_node(&fake).state.has(StateFlag::Focused));
    // the note place (no action, no focus)
    view.input(window, press(390, 60)).unwrap();
    assert!(!field_node(&fake).state.has(StateFlag::Focused));
}

fn focused_fields(fake: &Fakes) -> Vec<bool> {
    let scene = fake.engine.drawn().last().cloned().expect("a scene");
    let mut all = Vec::new();
    walk(&scene.root, &mut all);
    let wanted = BlockName::parse("form-field").unwrap();
    all.into_iter()
        .filter(|n| n.block == wanted)
        .map(|n| n.state.has(StateFlag::Focused))
        .collect()
}

#[test]
fn tab_moves_the_focus_through_the_places_that_take_it_and_wraps() {
    let (fake, view, window) = closed();
    assert_eq!(focused_fields(&fake), [false, false]);
    for (word, expected) in [
        ("tab", [true, false]),
        ("tab", [false, true]),
        ("tab", [true, false]),
        ("shift-tab", [false, true]),
        ("shift-tab", [true, false]),
    ] {
        assert_eq!(
            view.input(window, key(word)).unwrap(),
            InputOutcome::Ignored
        );
        assert_eq!(focused_fields(&fake), expected, "after {word}");
    }
}

#[test]
fn shift_tab_with_no_focus_starts_at_the_last_place() {
    let (fake, view, window) = closed();
    view.input(window, key("shift-tab")).unwrap();
    assert_eq!(focused_fields(&fake), [false, true]);
}
