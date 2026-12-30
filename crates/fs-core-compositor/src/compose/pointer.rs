//! What a pointer can do in a composed window: the heads of the columns of a table (a press sorts, a drag of the border resizes, a drag of the
//! head moves the column), the dividers between panes, and the layouts those make. All of it is decided from the geometry the compose noted;
//! nothing here draws or reads input.
//!
//! Pattern: Value objects and pure queries over a composed window.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::NodeId;

use super::routes::Composed;
use crate::description::ElementId;

/// The head of a column of a table that a press sorts by: the place of the table and the field of the column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Head {
    pub(crate) place: ElementId,
    pub(crate) field: String,
    /// The place of the head among the column nodes of the table (the engine counts its columns the same way).
    pub(crate) index: u32,
    /// The head cell in the window: left, top, width, height.
    pub(crate) rect: (i32, i32, u32, u32),
}

/// How far a pointer may be from the line of a divider and still hold it.
pub(super) const DIVIDER_BAND: i32 = 4;

/// What a divider moves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum DividerKind {
    /// The boundary after the part `index` of the `split` frame at `place`; `lengths` are the lengths of all parts now, `first` is the
    /// start of the first part.
    Split {
        place: ElementId,
        index: usize,
        lengths: Vec<u32>,
        first: i32,
    },
    /// The side of a `list-detail` page; `origin` is its left edge, `most` the widest it may be.
    Side { origin: i32, most: u32 },
}

/// A divider between two panes that a pointer can hold and move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Divider {
    pub(crate) kind: DividerKind,
    pub(crate) along_x: bool,
    /// The position of the divider line along the axis.
    pub(crate) line: i32,
    /// Where the line stands across the axis: start and length.
    pub(crate) cross: (i32, u32),
    /// The least length of a part.
    pub(crate) least: u32,
}

/// What a moved divider makes of the window-local state of the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resized {
    /// The lengths (as shares) of the parts of the `split` frame at this place.
    Split(ElementId, Vec<u32>),
    /// The width of the side of a `list-detail` page.
    Side(u32),
}

impl Composed {
    /// What a press on `node` sorts by: the place of the table and the choice that follows from the choice `now` of each table (the first press
    /// on a head sorts ascending, the next on the same head the other way round); none when the node is no head of a column.
    #[must_use]
    pub fn sort_for_press(
        &self,
        node: NodeId,
        now: &std::collections::BTreeMap<ElementId, super::menu::SortChoice>,
    ) -> Option<(ElementId, super::menu::SortChoice)> {
        let head = self.heads.get(&node)?;
        let choice = super::menu::SortChoice::after_press(now.get(&head.place), &head.field);
        Some((head.place.clone(), choice))
    }

    /// The head of a column that stands at this point of the window (the pointer is on it), if there is one.
    #[must_use]
    pub fn head_at(&self, point: fs_core_engine::Point) -> Option<NodeId> {
        self.heads.iter().find_map(|(node, head)| {
            let (x, y, width, height) = head.rect;
            let inside = point.x >= x
                && point.y >= y
                && i64::from(point.x) < i64::from(x) + i64::from(width)
                && i64::from(point.y) < i64::from(y) + i64::from(height);
            inside.then_some(*node)
        })
    }

    /// The divider (its number in this window) that a pointer at this point holds: the point is within a few pixels of its line.
    #[must_use]
    pub fn divider_at(&self, point: fs_core_engine::Point) -> Option<usize> {
        self.dividers.iter().position(|divider| {
            let (along, across) = if divider.along_x {
                (point.x, point.y)
            } else {
                (point.y, point.x)
            };
            let (start, length) = divider.cross;
            (along - divider.line).abs() <= DIVIDER_BAND
                && across >= start
                && i64::from(across) < i64::from(start) + i64::from(length)
        })
    }

    /// What the window-local state becomes when the divider `index` is dragged to `point`: the parts keep at least their least length, the sum of
    /// the two parts around the divider stays. None when there is no such divider or nothing changes.
    #[must_use]
    pub fn resized(&self, index: usize, point: fs_core_engine::Point) -> Option<Resized> {
        let divider = self.dividers.get(index)?;
        let at = if divider.along_x { point.x } else { point.y };
        match &divider.kind {
            DividerKind::Side { origin, most } => {
                let width = (i64::from(at) - i64::from(*origin)).clamp(
                    i64::from(divider.least),
                    i64::from((*most).max(divider.least)),
                );
                let width = u32::try_from(width).unwrap_or(divider.least);
                (i64::from(width) != i64::from(divider.line) - i64::from(*origin))
                    .then_some(Resized::Side(width))
            }
            DividerKind::Split {
                place,
                index,
                lengths,
                first,
            } => {
                let before: i64 = lengths[..*index].iter().map(|n| i64::from(*n)).sum();
                let start = i64::from(*first) + before;
                let pair = i64::from(lengths[*index]) + i64::from(lengths[*index + 1]);
                let least = i64::from(divider.least).min(pair / 2);
                let one = (i64::from(at) - start).clamp(least, pair - least);
                let mut next = lengths.clone();
                next[*index] = u32::try_from(one).unwrap_or(divider.least);
                next[*index + 1] = u32::try_from(pair - one).unwrap_or(divider.least);
                (&next != lengths).then(|| Resized::Split(place.clone(), next))
            }
        }
    }

    /// How many nodes are heads of columns (a diagnostic, like [`Composed::route_count`]).
    #[must_use]
    pub fn head_count(&self) -> usize {
        self.heads.len()
    }
}
