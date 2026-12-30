//! What a scroll step over a node comes to: a list or a table that does not fit moves its first shown item (vertical steps), a table wider
//! than its area moves sideways (horizontal steps).
//!
//! Pattern: Pure decision over the composed window.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::NodeId;

use super::decide::Next;
use crate::compose::Composed;
use crate::description::ElementId;

/// A scroll step over a node of a list that does not fit: `vertical` > 0 moves down (the first shown item grows by that many, never past
/// the last page), < 0 moves up (never before the first item). A table wider than its area takes a `horizontal` step first (40 px a step, never
/// past the end, negative steps move back); when one gesture carries both steps, the sideways step wins on such a table and the vertical step
/// is dropped (the wheel and a pad report one axis at a time, so this is the rare case), on any other node the vertical step counts.
pub(super) fn scroll_next(
    composed: &Composed,
    node: NodeId,
    steps: (i32, i32),
    now: &std::collections::BTreeMap<ElementId, usize>,
    now_x: &std::collections::BTreeMap<ElementId, u32>,
) -> Next {
    let (horizontal, vertical) = steps;
    let Some(scroll) = composed.scroll(node) else {
        return Next::Nothing;
    };
    if horizontal != 0 && scroll.last_x > 0 {
        // a table wider than its area: a sideways step moves it by the least a column may be
        let current = now_x
            .get(&scroll.place)
            .copied()
            .unwrap_or(0)
            .min(scroll.last_x);
        let step = horizontal
            .unsigned_abs()
            .saturating_mul(fs_object_grid_layout::MIN_PX);
        let moved = if horizontal > 0 {
            current.saturating_add(step).min(scroll.last_x)
        } else {
            current.saturating_sub(step)
        };
        return Next::ScrollX(scroll.place.clone(), moved);
    }
    let current = now
        .get(&scroll.place)
        .copied()
        .unwrap_or(0)
        .min(scroll.last_first);
    let step = usize::try_from(vertical.unsigned_abs()).unwrap_or(usize::MAX);
    let first = if vertical >= 0 {
        current.saturating_add(step).min(scroll.last_first)
    } else {
        current.saturating_sub(step)
    };
    Next::Scroll(scroll.place.clone(), first)
}
