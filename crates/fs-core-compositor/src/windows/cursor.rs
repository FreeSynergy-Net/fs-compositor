//! The shape of the pointer over a grid: the compositor decides it from where the pointer is and what it holds, the engine draws it. Over the
//! border of a column head the pointer is a left-right resize, over a head it is the open hand (the head can be picked up), while a head is moved
//! it is the closed hand, while a border is dragged it is the left-right resize; everywhere else the ordinary arrow.
//!
//! Pattern: Pure decision over the composed window, and one setter that tells the engine outside the lock.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_contract::WindowRef;
use fs_core_engine::{Cursor, Point};

use super::compositor::{Ports, StampedView};
use super::connection::Drawer;
use crate::compose::{Composed, HeadGesture};

/// The cursor for a pointer at `at` that holds `held`: what is held decides first, else what the pointer is over.
fn cursor_for(composed: &Composed, held: Option<&HeadGesture>, at: Option<Point>) -> Cursor {
    match held {
        Some(HeadGesture::Reorder { .. }) => return Cursor::Grabbing,
        Some(HeadGesture::Resize { .. }) => return Cursor::ResizeHorizontal,
        _ => {}
    }
    let Some(hit) = at.and_then(|point| composed.head_hit(point)) else {
        return Cursor::Default;
    };
    if !composed.can_change(&hit.place) {
        Cursor::Default
    } else if hit.border {
        Cursor::ResizeHorizontal
    } else {
        Cursor::Grab
    }
}

impl<P: Ports> StampedView<P> {
    /// Tells the engine the shape of the pointer after an input at `at` (none: the input had no position, the arrow).
    pub(super) fn point_cursor(
        &self,
        subject: &fs_core_compositor_contract::ActorRef,
        window: WindowRef,
        at: Option<Point>,
    ) {
        let (target, cursor) = {
            let mut table = self.compositor.lock();
            let Ok(owned) = table.own(subject, window) else {
                // the input closed the window: nothing to draw a cursor on
                return;
            };
            let Some(drawn) = owned.drawn.as_ref() else {
                return;
            };
            let cursor = cursor_for(&drawn.composed, owned.menu.head.as_ref(), at);
            let target = drawn.target;
            // the engine is told only when the shape changes or the surface is a new one
            if owned.cursor == (Some(target), cursor) {
                return;
            }
            owned.cursor = (Some(target), cursor);
            (target, cursor)
        };
        self.compositor.shared.draw.set_cursor(target, cursor);
    }
}
