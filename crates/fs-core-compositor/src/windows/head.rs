//! What the pointer does on a column head: a press that may become a sort, a border drag that resizes, a head drag that moves the column; what
//! each step and the release come to.
//!
//! Pattern: Pure decision over the composed window (state of the gesture in, next state and the layout it made out).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::Point;

use super::decide::{Local, Next};
use crate::compose::{Composed, HeadGesture, LayoutChange, MenuState, SortChoice};
use crate::description::ElementId;

/// What one step of the pointer on a column head comes to.
pub(super) struct HeadStep {
    /// What the pointer holds on a head from now on (none after the release).
    pub(super) gesture: Option<HeadGesture>,
    /// The layout the step made (a column resized or moved).
    pub(super) change: Option<LayoutChange>,
    /// Whether the host is told the new layout (the release), not only the window drawn with it (the moves).
    pub(super) emit: bool,
    /// The sort a click on a head made.
    pub(super) sort: Option<(ElementId, SortChoice)>,
    /// The pointer lost the window (the focus went) while it held a head or a divider: what the drag changed is given back, nothing is told.
    pub(super) abort: bool,
}

/// The part of a drag that moves a head before a release counts as a click: a few pixels.
const CLICK_SLOP: i32 = 4;

pub(super) fn step(gesture: Option<HeadGesture>) -> Next {
    Next::Head(Box::new(HeadStep {
        gesture,
        change: None,
        emit: false,
        sort: None,
        abort: false,
    }))
}

/// The pointer moved while it holds a head.
pub(super) fn head_move(composed: &Composed, held: &HeadGesture, point: Point) -> Next {
    match held {
        HeadGesture::Resize {
            place,
            field,
            left,
            right,
            grab,
        } => {
            let pixels = width_at(*left, *grab, point.x);
            // a press that did not move keeps the layout it found
            let change = (pixels != width_at(*left, *grab, *right - *grab))
                .then(|| composed.resized_layout(place, field, pixels))
                .flatten();
            Next::Head(Box::new(HeadStep {
                gesture: Some(held.clone()),
                change,
                emit: false,
                sort: None,
                abort: false,
            }))
        }
        HeadGesture::Click {
            place,
            field,
            start,
        } if (point.x - start.x).abs() >= CLICK_SLOP || (point.y - start.y).abs() >= CLICK_SLOP => {
            let left = composed.head_hit(*start).map_or(start.x, |hit| hit.left);
            step(Some(HeadGesture::Reorder {
                place: place.clone(),
                field: field.clone(),
                at: point,
                grab: start.x.saturating_sub(left),
            }))
        }
        HeadGesture::Reorder {
            place, field, grab, ..
        } => step(Some(HeadGesture::Reorder {
            place: place.clone(),
            field: field.clone(),
            at: point,
            grab: *grab,
        })),
        HeadGesture::Click { .. } => step(Some(held.clone())),
    }
}

/// The pointer went up while it holds a head: a click sorts, a resize and a move end and tell the host the new layout.
pub(super) fn head_release(
    composed: &Composed,
    held: &HeadGesture,
    point: Point,
    local: &Local<'_>,
) -> Next {
    let mut done = HeadStep {
        gesture: None,
        change: None,
        emit: true,
        sort: None,
        abort: false,
    };
    match held {
        HeadGesture::Click { place, field, .. } => {
            let choice = SortChoice::after_press(local.sort.get(place), field);
            done.sort = Some((place.clone(), choice));
        }
        HeadGesture::Resize {
            place,
            field,
            left,
            right,
            grab,
        } => {
            let pixels = width_at(*left, *grab, point.x);
            if pixels != width_at(*left, *grab, *right - *grab) {
                done.change = composed.resized_layout(place, field, pixels);
            }
        }
        HeadGesture::Reorder {
            place, field, grab, ..
        } => {
            done.change = composed.reordered_layout(place, field, point, *grab);
        }
    }
    Next::Head(Box::new(done))
}

/// The width of a column whose left edge is `left` when the pointer is at `x` and was `grab` pixels left of the right edge when it went down.
fn width_at(left: i32, grab: i32, x: i32) -> u32 {
    u32::try_from(x.saturating_add(grab).saturating_sub(left).max(0)).unwrap_or(0)
}

/// The picture of a step on a head: the layouts, the sorts and what the pointer holds (a move of a held head moves the ghost).
type HeadPicture = (
    std::collections::BTreeMap<ElementId, fs_object_grid_layout::GridLayout>,
    std::collections::BTreeMap<ElementId, SortChoice>,
    Option<HeadGesture>,
);

pub(super) fn head_picture(menu: &MenuState) -> HeadPicture {
    (menu.grid.clone(), menu.sort.clone(), menu.head.clone())
}
