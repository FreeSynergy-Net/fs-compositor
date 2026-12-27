//! The layout: a deterministic split of a rectangle. Algorithm (the only one): the window is a frame bar of the height of the frame at
//! the top and the content area below it; a list of children shares an area EQUALLY along one axis (the remainder of the division goes
//! to the last child, so nothing is left over); a split goes left to right unless its setting `direction` is `rows`; tabs show ONLY the
//! active child (the setting `active` names its place, default the first) on the whole area; the places of a page stack top to bottom;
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

    /// Shares the rectangle top to bottom among children of which some have a fixed height (`Some`): a fixed child takes its height (never
    /// more than what is left), the others share the rest equally, the last of them takes the remainder.
    pub(crate) fn share_rows(self, fixed: &[Option<u32>]) -> Vec<Rect> {
        let taken: u32 = fixed
            .iter()
            .flatten()
            .fold(0, |sum, h| sum.saturating_add(*h));
        let taken = taken.min(self.height);
        let flexible = fixed.iter().filter(|h| h.is_none()).count();
        let rest = Rect {
            height: self.height - taken,
            ..self
        };
        let mut shares = rest.share(flexible, false).into_iter();
        let mut left = self.height;
        let mut y = self.y;
        let last_flexible = fixed.iter().rposition(Option::is_none);
        fixed
            .iter()
            .enumerate()
            .map(|(index, height)| {
                let height = match height {
                    Some(h) => (*h).min(left),
                    None if Some(index) == last_flexible => left,
                    None => shares.next().map_or(0, |one| one.height).min(left),
                };
                let at = Rect { y, height, ..self };
                left -= height;
                y = y.saturating_add(i32::try_from(height).unwrap_or(i32::MAX));
                at
            })
            .collect()
    }
}
