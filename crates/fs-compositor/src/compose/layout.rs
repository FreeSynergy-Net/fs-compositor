//! The layout: a deterministic split of a rectangle. Algorithm (the only one): the window is a frame bar of the height of the frame at
//! the top and the content area below it; a list of children shares an area EQUALLY along one axis (the remainder of the division goes
//! to the last child, so nothing is left over); a split goes left to right unless its setting `axis` is `column` (its setting `sizes` gives unequal shares, see `split_frame`); tabs show ONLY the
//! active child (the setting `active` names its place, default the first) on the whole area; the places of a page stack top to bottom (see `rows`);
//! the items of a block stack top to bottom at the height of an item and the items that do not fit are not shown (paging comes later).
//!
//! Pattern: Pure function over a value object (no state, no clock).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine_contract::Geometry;

use super::refusal::{ComposeCode, ComposeRefusal, refuse};

/// A rectangle in logical pixels, relative to the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Rect {
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) width: u32,
    pub(crate) height: u32,
}

impl Rect {
    pub(crate) fn geometry(self) -> Result<Geometry, ComposeRefusal> {
        Geometry::new(self.x, self.y, self.width, self.height)
            .map_err(|_| refuse(ComposeCode::SizeBad, "what", "geometry"))
    }

    /// Shares the rectangle equally among `count` children along one axis; the last child gets the remainder.
    pub(crate) fn share(self, count: usize, along_x: bool) -> Vec<Rect> {
        let count = u32::try_from(count).unwrap_or(u32::MAX).max(1);
        let total = if along_x { self.width } else { self.height };
        let each = total / count;
        (0..count)
            .map(|index| {
                let start = each * index;
                let length = if index + 1 == count {
                    total - start
                } else {
                    each
                };
                let offset = i32::try_from(start).unwrap_or(i32::MAX);
                if along_x {
                    Rect {
                        x: self.x + offset,
                        width: length,
                        ..self
                    }
                } else {
                    Rect {
                        y: self.y + offset,
                        height: length,
                        ..self
                    }
                }
            })
            .collect()
    }
}
