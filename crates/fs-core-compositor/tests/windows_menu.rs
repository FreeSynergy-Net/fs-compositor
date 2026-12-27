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

#[test]
fn cm1_a_command_line_is_an_entry_and_its_press_hands_off_that_command_only() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    assert_eq!(
        entries(&fake).iter().map(label).collect::<Vec<_>>(),
        ["File", "Open", "Delete"]
    );
    let (x, y) = center(&by_label(&fake, "Open"));
    match view.input(window, press(x, y)).unwrap() {
        InputOutcome::HandedOff(request) => {
            assert_eq!(request.command.as_str(), "tasks.open");
            assert_eq!(request.source, 1);
            assert!(request.record.is_none());
        }
        other => panic!("a hand-off was expected, got {other:?}"),
    }
}

#[test]
fn cm2_a_line_whose_condition_does_not_hold_is_disabled_and_yields_nothing() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let delete = by_label(&fake, "Delete");
    assert_eq!(delete.state, NodeState::default().with(StateFlag::Disabled));
    let (x, y) = center(&delete);
    assert_eq!(
        view.input(window, press(x, y)).unwrap(),
        InputOutcome::Ignored
    );
}

#[test]
fn a_menu_that_only_opens_has_no_route_and_a_miss_yields_nothing() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (x, y) = center(&by_label(&fake, "File"));
    assert_eq!(
        view.input(window, press(x, y)).unwrap(),
        InputOutcome::Ignored
    );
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
