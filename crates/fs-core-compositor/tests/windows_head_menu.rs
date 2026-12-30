//! The menu of a column head through the window table and the fakes of the ports: a right click on a head opens the menu at the pointer, a
//! press on "hide" hides the column and tells the host the layout, any other press only closes the menu.
//!
//! Pattern: Example-based rows over the window table (the pointer positions are the engine's raw input).
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;
mod table_support;
mod windows_support;

#[path = "windows_support/grid.rs"]
mod grid;

use fs_core_compositor::windows::InputOutcome;
use fs_core_compositor_contract::Engine;
use fs_core_engine::{Gesture, Node, Point};
use grid::{drawn, point, raw, setup};
use windows_support::{Fakes, person, request};

/// The lines of the head menu in the last scene: the label and the place of each menu entry that is a child of the root.
fn lines(fake: &Fakes) -> Vec<(String, Point)> {
    let scene = fake.engine.drawn().last().cloned().expect("a scene");
    scene
        .root
        .children
        .iter()
        .filter(|node| node.block.as_str() == "menu-entry")
        .filter(|node| node.slots.iter().any(|slot| slot.name.as_str() == "label"))
        .map(|node: &Node| {
            (
                grid::text_of(node),
                Point {
                    x: node.geometry.x() + 5,
                    y: node.geometry.y() + 5,
                },
            )
        })
        .collect()
}

#[test]
fn a_right_click_on_a_head_opens_the_menu_and_hide_removes_the_column() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (heads, _) = drawn(&fake);
    let on_head = point(heads[1].1 + 10, &fake);
    assert!(lines(&fake).is_empty(), "no menu yet");
    view.input(window, raw(Gesture::ContextRequest(on_head), on_head))
        .unwrap();
    let opened = lines(&fake);
    assert_eq!(opened[0].0, "title", "the first line hides the column");
    assert!(
        opened.len() >= 3,
        "the fields and the two sorts: {opened:?}"
    );
    let outcome = view
        .input(window, raw(Gesture::Press(opened[0].1), opened[0].1))
        .unwrap();
    assert!(
        matches!(outcome, InputOutcome::GridLayoutChanged { .. }),
        "{outcome:?}"
    );
    assert!(lines(&fake).is_empty(), "the menu closed");
    assert_eq!(drawn(&fake).0.len(), heads.len() - 1, "one column less");
}

#[test]
fn a_press_elsewhere_only_closes_the_menu() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (heads, _) = drawn(&fake);
    let on_head = point(heads[0].1 + 10, &fake);
    view.input(window, raw(Gesture::ContextRequest(on_head), on_head))
        .unwrap();
    assert!(!lines(&fake).is_empty(), "the menu is open");
    let away = Point { x: 2000, y: 2000 };
    let outcome = view.input(window, raw(Gesture::Press(away), away)).unwrap();
    assert_eq!(outcome, InputOutcome::Ignored);
    assert!(lines(&fake).is_empty(), "the menu closed");
    assert_eq!(drawn(&fake).0.len(), heads.len(), "no column changed");
}
