//! The shape of the pointer over a grid through the window table and the fakes: the open hand over a head, the left-right resize over the
//! border of a head, the closed hand while a head is moved, the arrow elsewhere.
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
use fs_core_engine::{Cursor, Gesture, Point};
use grid::{drawn, point, raw, setup};
use windows_support::{Fakes, person, request};

fn shape(fake: &Fakes) -> Cursor {
    let target = fake.draw.log().drawn[0];
    fake.engine.cursor_of(target)
}

#[test]
fn the_pointer_shape_follows_the_head_the_border_and_the_held_head() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (heads, _) = drawn(&fake);
    let (left, width) = (heads[0].1, heads[0].2);
    let hover = |at: Point| {
        view.input(window, raw(Gesture::Move(at), at)).unwrap();
    };
    let on_head = point(left + 10, &fake);
    hover(on_head);
    assert_eq!(shape(&fake), Cursor::Grab, "a head can be picked up");
    let on_border = point(left + i32::try_from(width).unwrap() - 2, &fake);
    hover(on_border);
    assert_eq!(shape(&fake), Cursor::ResizeHorizontal, "the border resizes");
    let away = Point { x: 2000, y: 2000 };
    hover(away);
    assert_eq!(shape(&fake), Cursor::Default, "elsewhere the arrow");
    // a head that is moved shows the closed hand until the release
    view.input(window, raw(Gesture::Press(on_head), on_head))
        .unwrap();
    let far = point(left + 60, &fake);
    view.input(window, raw(Gesture::Move(far), far)).unwrap();
    assert_eq!(shape(&fake), Cursor::Grabbing, "while a head is moved");
    view.input(window, raw(Gesture::Release(far), far)).unwrap();
    assert_eq!(
        shape(&fake),
        Cursor::Grab,
        "after the release the pointer is over a head again"
    );
}
