//! The table-with-a-grid case of the window tests: the window table over the fakes, the engine's raw input and the readers of the last scene.
//!
//! Pattern: Test fixture builder.
//!
//! Written with AI help (Claude Sonnet 5.5).
#![allow(dead_code)] // each test file uses a part

use fs_core_compositor::windows::CompositorLimits;
use fs_core_compositor_sources::{Admitted, FormData, ModuleName, Need};
use fs_core_engine::{Gesture, Node, Point, RawInput, SlotName, SlotValue};

use crate::compose_support;
use crate::table_support::{DESCRIPTION, RECORDS};
use crate::windows_support::{Fakes, fakes_described, frontend, read_text};

pub fn setup() -> Fakes {
    let described = DESCRIPTION.replace(
        "block = \"table\"\nsource = 1\n",
        "block = \"table\"\nsource = 1\nset = { grid = \"tasks\" }\n",
    );
    let fake = fakes_described(
        CompositorLimits::standard(),
        vec![(frontend(), read_text(&described))],
    );
    fake.link.admit_everywhere(
        Admitted {
            module: ModuleName::parse("tasks").unwrap(),
            need: Need::at_least(1),
        },
        1,
        vec![FormData {
            form: compose_support::task_form(),
            pages: vec![RECORDS.as_bytes().to_vec()],
        }],
    );
    fake
}

pub fn raw(gesture: Gesture, at: Point) -> RawInput {
    RawInput {
        position: Some(at),
        gesture,
    }
}

pub fn find<'a>(node: &'a Node, block: &str) -> Option<&'a Node> {
    if node.block.as_str() == block {
        return Some(node);
    }
    node.children.iter().find_map(|child| find(child, block))
}

pub fn list<'a>(node: &'a Node, name: &str) -> &'a [Node] {
    let wanted = SlotName::parse(name).unwrap();
    match node.slots.iter().find(|slot| slot.name == wanted) {
        Some(slot) => match &slot.value {
            SlotValue::List(items) => items,
            other => panic!("{name}: {other:?}"),
        },
        None => &[],
    }
}

pub fn text_of(node: &Node) -> String {
    match node
        .slots
        .iter()
        .find(|slot| slot.name == SlotName::parse("label").unwrap())
        .map(|slot| &slot.value)
    {
        Some(SlotValue::Text(text)) => text.as_str().to_owned(),
        other => panic!("label: {other:?}"),
    }
}

/// The heads (label, left, width) and the first cell of each row of the table in the last scene the engine drew.
pub fn drawn(fake: &Fakes) -> (Vec<(String, i32, u32)>, Vec<String>) {
    let scene = fake.engine.drawn().last().cloned().expect("a scene");
    let table = find(&scene.root, "table").expect("the table");
    let heads = list(table, "columns")
        .iter()
        .map(|head| (text_of(head), head.geometry.x(), head.geometry.width()))
        .collect();
    let rows = list(table, "rows")
        .iter()
        .map(|row| text_of(&list(row, "cells")[0]))
        .collect();
    (heads, rows)
}

pub fn point(x: i32, fake: &Fakes) -> Point {
    let scene = fake.engine.drawn().last().cloned().expect("a scene");
    let table = find(&scene.root, "table").expect("the table");
    Point {
        x,
        y: list(table, "columns")[0].geometry.y() + 1,
    }
}
