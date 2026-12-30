//! The ghost of a dragged column follows the pointer: every move while a head is held draws the window again with the new pointer position,
//! also when the drop place stays the same.
//!
//! Pattern: Example-based rows over the window table (the pointer positions are the engine's raw input).
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;
mod table_support;
mod windows_support;

#[path = "windows_support/grid.rs"]
mod grid;

use fs_core_compositor_contract::Engine;
use fs_core_engine::{Gesture, SlotValue};
use grid::{drawn, find, point, raw, setup};
use windows_support::{Fakes, person, request};

/// The raw pointer position (`drag-x`) on the table node of the last scene.
fn drag_x(fake: &Fakes) -> i64 {
    let scene = fake.engine.drawn().last().cloned().expect("a scene");
    let table = find(&scene.root, "table").expect("the table");
    match table
        .slots
        .iter()
        .find(|slot| slot.name.as_str() == "drag-x")
        .map(|slot| &slot.value)
    {
        Some(SlotValue::Number(value)) => *value,
        other => panic!("drag-x: {other:?}"),
    }
}

#[test]
fn every_move_of_a_held_head_updates_the_ghost_position() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (heads, _) = drawn(&fake);
    let start = point(heads[0].1 + 10, &fake);
    view.input(window, raw(Gesture::Press(start), start))
        .unwrap();
    let first = point(start.x + 20, &fake);
    view.input(window, raw(Gesture::Move(first), first))
        .unwrap();
    assert_eq!(drag_x(&fake), i64::from(first.x), "the first move");
    // a few pixels further: the drop place does not change, the ghost still follows
    let second = point(first.x + 7, &fake);
    view.input(window, raw(Gesture::Move(second), second))
        .unwrap();
    assert_eq!(drag_x(&fake), i64::from(second.x), "the second move");
}
