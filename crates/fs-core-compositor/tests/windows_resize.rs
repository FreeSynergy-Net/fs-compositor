//! A border drag changes the width of the dragged column only: every other column keeps the width it is drawn at, and the columns right of it
//! shift; the release keeps what the drag showed.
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
use fs_core_engine::Gesture;
use grid::{drawn, point, raw, setup};
use windows_support::{person, request};

#[test]
fn a_resize_changes_only_the_dragged_column_and_shifts_the_ones_right_of_it() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (before, _) = drawn(&fake);
    let (left, width) = (before[0].1, before[0].2);
    let border = point(left + i32::try_from(width).unwrap() - 2, &fake);
    view.input(window, raw(Gesture::Press(border), border))
        .unwrap();
    let to = point(border.x + 30, &fake);
    view.input(window, raw(Gesture::Move(to), to)).unwrap();
    let (during, _) = drawn(&fake);
    assert_eq!(during[0].2, width + 30, "the dragged column grew");
    assert_eq!(during[1].2, before[1].2, "the neighbour keeps its width");
    assert_eq!(during[2].2, before[2].2, "the last column keeps its width");
    assert_eq!(during[1].1, before[1].1 + 30, "the neighbour shifts right");
    view.input(window, raw(Gesture::Release(to), to)).unwrap();
    let (after, _) = drawn(&fake);
    assert_eq!(
        after.iter().map(|h| h.2).collect::<Vec<_>>(),
        during.iter().map(|h| h.2).collect::<Vec<_>>(),
        "the release keeps what the drag showed"
    );
}
