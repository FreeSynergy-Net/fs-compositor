//! The tree of places, binds, settings and menu lines (ported in spirit from the old place-tree rows): order, nesting, byte order of the
//! settings, the selectors of a bind.
//!
//! Pattern: Example-based test over small descriptions.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use common::{minimal_with, read};
use fs_engine_compositor::description::{BindFrom, BindRole, PlaceContent, PlaceFrame};

const NESTED: &str = r#"
schema = 3
kind = "frontend"
id = "nested"
extends = "net.example.Nested"
exec = "fs-forms-run"
title = "nested-title"

[[source]]
elem = "source:1"
n = 1
contract = "demo@>=0.1.0, <0.2.0"
type = "Demo"
scope = "all"

[[page]]
elem = "page:main"
page = "main"
frame = "workbench"
navigation = "list-detail"

[[page.place]]
elem = "frame:main"
at = "main"
frame = "split"
set = { sizes = "35 65", axis = "row" }

[[page.place.place]]
elem = "block:main/a"
at = "a"
block = "grid"
source = 1
set = { view = "month", variant = "compact" }

[[page.place.place.bind]]
elem = "bind:a/1"
slot = "card-title"
nth = 0
field = "title"
role = "compact"

[[page.place.place.bind]]
elem = "bind:a/2"
slot = "menu"
nth = 1
command = "demo.add"

[[page.place.place]]
elem = "block:main/b"
at = "b"
block = "empty-state"
"#;

#[test]
fn a_frame_keeps_its_children_in_file_order_and_its_settings_in_byte_order() {
    let description = read(NESTED).unwrap();
    let PlaceContent::Frame(frame) = &description.pages[0].places[0].content else {
        panic!("a frame")
    };
    assert_eq!(frame.frame, PlaceFrame::Split);
    let names: Vec<&str> = frame.set.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["axis", "sizes"]);
    let children: Vec<&str> = frame.children.iter().map(|c| c.at.as_str()).collect();
    assert_eq!(children, ["a", "b"]);
    let PlaceContent::Block(first) = &frame.children[0].content else {
        panic!("a block")
    };
    assert_eq!(first.binds.len(), 2);
    assert!(matches!(
        &first.binds[0].from,
        BindFrom::Field {
            role: BindRole::Compact,
            ..
        }
    ));
    assert!(matches!(&first.binds[1].from, BindFrom::Command(_)));
    assert_eq!(first.binds[1].nth, 1);
}

#[test]
fn a_field_bind_needs_its_role_and_a_role_needs_a_field() {
    let place_bind = |keys: &str| {
        let bind = format!(
            "source = 1\n\n[[page.place.bind]]\nelem = \"bind:x\"\nslot = \"value\"\n{keys}\n[[action]]"
        );
        minimal_with("source = 1\n\n[[action]]", &bind)
    };
    assert!(read(&place_bind("field = \"due\"\n")).is_err(), "no role");
    assert!(read(&place_bind("field = \"due\"\nrole = \"input\"\n")).is_ok());
    assert!(
        read(&place_bind("role = \"input\"\n")).is_err(),
        "a role without a field"
    );
}

#[test]
fn menu_lines_nest_and_a_command_needs_its_source() {
    let menu = |entry: &str| {
        let text = format!(
            "\n[[menu]]\nelem = \"menu:1\"\nkind = \"menu\"\nlabel = \"menu-demo\"\n\n[[menu.entries]]\nelem = \"menu:1.0\"\n{entry}\n[[source]]"
        );
        minimal_with("[[source]]", &text)
    };
    let description = read(&menu(
        "kind = \"command\"\nsource = 1\ncommand = \"demo.add\"\nkey = \"ctrl+n\"\n",
    ))
    .unwrap();
    assert_eq!(
        description.menu[0].children[0]
            .shortcut
            .as_ref()
            .unwrap()
            .as_str(),
        "ctrl+n"
    );
    assert!(read(&menu("kind = \"command\"\ncommand = \"demo.add\"\n")).is_err());
}
