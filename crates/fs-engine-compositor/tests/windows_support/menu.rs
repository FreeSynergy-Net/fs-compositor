//! The menu fixture of the window rows of the menu: a description with a menu, a window with it and the helpers that read the drawn
//! entries and make the inputs.
//!
//! Pattern: Test fixture builder.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine_contract::{BlockName, Gesture, Node, Point, RawInput, SlotName, SlotValue};
use fs_engine_compositor::windows::{CompositorLimits, InputOutcome};
use fs_engine_compositor_contract::Engine;

use super::{Fakes, fakes_described, frontend, person, read_text, request};

pub const MENU: &str = r#"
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

pub fn setup() -> Fakes {
    fakes_described(
        CompositorLimits::standard(),
        vec![(frontend(), read_text(MENU))],
    )
}

pub fn press(x: i32, y: i32) -> RawInput {
    RawInput {
        position: Some(Point { x, y }),
        gesture: Gesture::Press(Point { x, y }),
    }
}

pub fn walk<'a>(node: &'a Node, found: &mut Vec<&'a Node>) {
    found.push(node);
    for child in &node.children {
        walk(child, found);
    }
}

pub fn entries(fake: &Fakes) -> Vec<Node> {
    let scene = fake.engine.drawn().last().cloned().expect("a scene");
    let mut all = Vec::new();
    walk(&scene.root, &mut all);
    let wanted = BlockName::parse("menu-entry").unwrap();
    all.into_iter()
        .filter(|n| n.block == wanted)
        .cloned()
        .collect()
}

pub fn label(node: &Node) -> String {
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

pub fn center(node: &Node) -> (i32, i32) {
    let g = &node.geometry;
    (
        g.x() + i32::try_from(g.width() / 2).unwrap(),
        g.y() + i32::try_from(g.height() / 2).unwrap(),
    )
}

pub fn by_label(fake: &Fakes, wanted: &str) -> Node {
    entries(fake)
        .into_iter()
        .find(|n| label(n) == wanted)
        .unwrap_or_else(|| panic!("no entry {wanted}"))
}

pub fn names(fake: &Fakes) -> Vec<String> {
    entries(fake).iter().map(label).collect()
}

pub fn key(word: &str) -> RawInput {
    RawInput {
        position: None,
        gesture: Gesture::Key {
            key: fs_core_engine_contract::KeyName::parse(word).unwrap(),
            repeat: false,
        },
    }
}

/// A window with the menu opened by a press on its first line.
pub fn opened() -> (
    Fakes,
    fs_engine_compositor::windows::StampedView<super::TestPorts>,
    fs_engine_compositor_contract::WindowRef,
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
