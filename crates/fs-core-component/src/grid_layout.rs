//! The layout of a grid that a person sets: which columns are hidden, in what order the others stand and how wide they are.
//!
//! Pattern: Value Object + pure functions – a layout is a list of column entries by the stable id of the column (never a position); the person's
//! actions (hide, show, move, widen) make a NEW layout, and [`GridLayout::apply`] turns a grid into the grid the person sees. A column the layout
//! does not name stays where it was, after the named ones, so a column that is new to the program is never lost. A column without an id cannot be
//! named: it is always shown, last, in the order it had. The layout is a value only; where it is stored (the person's settings, as an object) and
//! who applies it (the compositor, before the scene is built) are not decided here.

mod text;

pub use text::{LayoutProblem, TEXT_MOST};

use crate::grid::{ColumnWidth, Grid, GridColumn, GridRow};

/// The most entries a layout keeps (data of the layout; a longer list is cut here).
pub const MOST_ENTRIES: usize = 64;

/// What the person set for one column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColumnSetting {
    /// The id of the column.
    pub id: String,
    /// The column is not shown.
    pub hidden: bool,
    /// The room the person gave it; none = what the program says.
    pub width: Option<ColumnWidth>,
}

impl ColumnSetting {
    /// An entry for this column: shown, no width set.
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            hidden: false,
            width: None,
        }
    }
}

/// The layout of one grid: the entries in the order the person wants the columns.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GridLayout {
    /// The entries, in order; an id stands once (the first wins).
    pub columns: Vec<ColumnSetting>,
}

impl GridLayout {
    fn position(&self, id: &str) -> Option<usize> {
        self.columns.iter().position(|c| c.id == id)
    }

    /// The layout with the entry of `id` (made shown and plain when it was not there, at the end), changed by `change`.
    fn with(&self, id: &str, change: impl FnOnce(&mut ColumnSetting)) -> Self {
        let mut out = self.clone();
        let at = out.position(id).unwrap_or_else(|| {
            out.columns.push(ColumnSetting::new(id));
            out.columns.len() - 1
        });
        change(&mut out.columns[at]);
        out.columns.truncate(MOST_ENTRIES);
        out
    }

    /// The layout without the column `id` shown.
    #[must_use]
    pub fn hide(&self, id: &str) -> Self {
        self.with(id, |c| c.hidden = true)
    }

    /// The layout with the column `id` shown again.
    #[must_use]
    pub fn show(&self, id: &str) -> Self {
        self.with(id, |c| c.hidden = false)
    }

    /// The layout with the column `id` at `to` among the entries (a place past the end is the end).
    #[must_use]
    pub fn move_to(&self, id: &str, to: usize) -> Self {
        let mut out = self.with(id, |_| ());
        if let Some(from) = out.position(id) {
            let entry = out.columns.remove(from);
            out.columns.insert(to.min(out.columns.len()), entry);
        }
        out
    }

    /// The layout with the column `id` given this room.
    #[must_use]
    pub fn widen(&self, id: &str, width: ColumnWidth) -> Self {
        self.with(id, |c| c.width = Some(width))
    }

    /// The grid the person sees: hidden columns gone, the others in the order of the layout (the unnamed ones after them, as they were), the widths
    /// the person set. The cells of every row follow the columns; the rows, the window and the variants are as they were.
    #[must_use]
    pub fn apply(&self, grid: &Grid) -> Grid {
        let mut order: Vec<usize> = Vec::new();
        for entry in self.columns.iter().take(MOST_ENTRIES) {
            let found = grid
                .columns
                .iter()
                .position(|c| c.id.as_deref() == Some(entry.id.as_str()));
            if let Some(at) = found.filter(|at| !order.contains(at)) {
                order.push(at);
            }
        }
        let rest: Vec<usize> = (0..grid.columns.len())
            .filter(|at| !order.contains(at))
            .collect();
        order.extend(rest);
        let setting = |column: &GridColumn| {
            let id = column.id.as_deref()?;
            self.columns.iter().find(|c| c.id == id)
        };
        let kept: Vec<usize> = order
            .into_iter()
            .filter(|&at| !setting(&grid.columns[at]).is_some_and(|c| c.hidden))
            .collect();
        let columns = kept
            .iter()
            .map(|&at| {
                let mut column = grid.columns[at].clone();
                if let Some(width) = setting(&column).and_then(|c| c.width) {
                    column.width = width;
                }
                column
            })
            .collect();
        let rows = grid
            .rows
            .iter()
            .map(|row| GridRow {
                cells: kept
                    .iter()
                    .map(|&at| row.cells.get(at).cloned().unwrap_or_default())
                    .collect(),
                ..row.clone()
            })
            .collect();
        Grid {
            columns,
            rows,
            ..grid.clone()
        }
    }
}

#[cfg(test)]
mod tests;
