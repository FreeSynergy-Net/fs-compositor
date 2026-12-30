//! The sideways size of a table: the width of each column (never below the least a column may be), and the sideways scroll when the columns
//! together are wider than the table (the offset the window keeps, the total and the visible width as slots for a scrollbar drawer).
//!
//! Pattern: Value objects and pure functions over the columns of a grid.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_component::grid::GridColumn;
use fs_core_engine::{Node, SlotValue};

use super::build::slot;
use super::refusal::ComposeRefusal;
use fs_object_grid_layout::ColumnWidth;

/// The least width of a column when the settings say nothing: the title text of a head, its sort arrow and the padding of both sides.
pub(super) const MIN_COLUMN_DEFAULT: u32 = 96;

/// How far a table is scrolled sideways and how far it can be: the pixels the heads and cells are moved left, and the most it can move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Sideways {
    pub(super) offset: u32,
    pub(super) most: u32,
    pub(super) total: u32,
    pub(super) visible: u32,
}

impl Sideways {
    /// The sideways scroll of columns `widths` wide in all, in a table `visible` wide, that the window has scrolled to `asked` pixels (never
    /// past the end).
    pub(super) fn of(widths: &[u32], visible: u32, asked: u32) -> Self {
        let total = widths
            .iter()
            .fold(0u32, |sum, width| sum.saturating_add(*width));
        let most = total.saturating_sub(visible);
        Self {
            offset: asked.min(most),
            most,
            total,
            visible,
        }
    }

    /// Whether the columns do not fit the table.
    pub(super) fn scrolls(&self) -> bool {
        self.most > 0
    }
}

/// The width of each column of a table `total` wide: a fixed column keeps its pixels, the other columns share what is left
/// by weight (a share by its number, a column that takes what its words need counts as one), and the last column takes the remainder of the
/// division. The head cell of a column has exactly this width, so a press lands on the column that is drawn there.
pub(super) fn column_widths(columns: &[GridColumn], total: u32, narrowest: u32) -> Vec<u32> {
    let mut left = total;
    let mut weights: Vec<u64> = Vec::with_capacity(columns.len());
    let mut fixed: Vec<Option<u32>> = Vec::with_capacity(columns.len());
    for column in columns {
        match column.width {
            ColumnWidth::Fixed(pixels) => {
                // a fixed column keeps its pixels even when they pass what is left: the table then scrolls sideways
                let pixels = u32::from(pixels);
                left = left.saturating_sub(pixels);
                fixed.push(Some(pixels));
                weights.push(0);
            }
            ColumnWidth::Share(weight) => {
                fixed.push(None);
                weights.push(u64::from(weight.max(1)));
            }
            ColumnWidth::Auto => {
                fixed.push(None);
                weights.push(1);
            }
        }
    }
    let sum: u64 = weights.iter().sum();
    let mut out: Vec<u32> = Vec::with_capacity(columns.len());
    let mut used: u32 = 0;
    let last = columns.len().saturating_sub(1);
    for (at, (pixels, weight)) in fixed.iter().zip(&weights).enumerate() {
        let width = match pixels {
            Some(pixels) => *pixels,
            None if at == last => total.saturating_sub(used),
            None => u32::try_from(u64::from(left) * weight / sum.max(1)).unwrap_or(0),
        };
        // no column is narrower than the least a column may be (a setting): the sum may then pass the table, and the table scrolls sideways
        let width = width.max(narrowest);
        used = used.saturating_add(width);
        out.push(width);
    }
    out
}

/// The slots of a table that scrolls: `count` and `offset` for rows that do not fit (the number of rows and the first one shown), `scroll-x`,
/// `width-total` and `width-visible` for columns wider than the table.
pub(super) fn scroll_slots(
    mut node: Node,
    sideways: &Sideways,
    rows: Option<(usize, usize)>,
) -> Result<Node, ComposeRefusal> {
    if let Some((count, first)) = rows {
        node = node
            .with_slot(slot("count")?, SlotValue::Number(number(count)))
            .with_slot(slot("offset")?, SlotValue::Number(number(first)));
    }
    if sideways.scrolls() {
        for (name, value) in [
            ("scroll-x", sideways.offset),
            ("width-total", sideways.total),
            ("width-visible", sideways.visible),
        ] {
            node = node.with_slot(slot(name)?, SlotValue::Number(i64::from(value)));
        }
    }
    Ok(node)
}

/// A count as the number a slot holds.
fn number(count: usize) -> i64 {
    i64::try_from(count).unwrap_or(i64::MAX)
}
