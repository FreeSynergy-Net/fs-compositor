//! What a person's layout does to a grid: which columns are hidden, in what order the others stand and how wide they are.
//!
//! Pattern: Pure functions over the stored value – the layout is a value of `fs-object-grid-layout` (entries by the stable id of a column, never a
//! position); the person's actions ([`hide`], [`show`], [`move_to`], [`widen`]) make a NEW layout, and [`apply`] turns a grid into the grid the
//! person sees. A column the layout does not name stays where it was, after the named ones, so a column that is new to the program is never lost.
//! A column without an id cannot be named: it is always shown, last, in the order it had. The layout is a value only; where it is stored (the
//! person's settings, as an object) is not decided here, and who applies it is the compositor, before the scene is built.

use fs_object_grid_layout::{ColumnSetting, ColumnWidth, GridLayout, MOST_ENTRIES};

use crate::grid::{Grid, GridColumn, GridRow};

fn position(layout: &GridLayout, id: &str) -> Option<usize> {
    layout.columns.iter().position(|c| c.id == id)
}

/// The layout with an entry for EVERY named column of `grid`, in the order the person sees them now (the entries of the layout first, the new
/// columns after, as [`apply`] orders them); entries of columns the grid no longer has are dropped. An action changes this full layout, so one
/// action never moves another column.
pub fn full(layout: &GridLayout, grid: &Grid) -> GridLayout {
    let mut columns: Vec<ColumnSetting> = Vec::new();
    for entry in &layout.columns {
        let known = grid
            .columns
            .iter()
            .any(|c| c.layout_id() == Some(entry.id.as_str()));
        if known && !columns.iter().any(|c| c.id == entry.id) {
            columns.push(entry.clone());
        }
    }
    for id in grid.columns.iter().filter_map(GridColumn::layout_id) {
        if !columns.iter().any(|c| c.id == id) {
            columns.push(ColumnSetting::new(id));
        }
    }
    columns.truncate(MOST_ENTRIES);
    GridLayout { columns }
}

/// The full layout of `grid`, with the entry of `id` changed by `change`; a column the grid does not have changes nothing.
fn with(
    layout: &GridLayout,
    grid: &Grid,
    id: &str,
    change: impl FnOnce(&mut ColumnSetting),
) -> GridLayout {
    let mut out = full(layout, grid);
    if let Some(at) = position(&out, id) {
        change(&mut out.columns[at]);
    }
    out
}

/// The layout with the column `id` of `grid` hidden.
#[must_use]
pub fn hide(layout: &GridLayout, grid: &Grid, id: &str) -> GridLayout {
    with(layout, grid, id, |c| c.hidden = true)
}

/// The layout with the column `id` of `grid` shown again.
#[must_use]
pub fn show(layout: &GridLayout, grid: &Grid, id: &str) -> GridLayout {
    with(layout, grid, id, |c| c.hidden = false)
}

/// The layout with the column `id` of `grid` at place `to` among the columns (a place past the end is the end).
#[must_use]
pub fn move_to(layout: &GridLayout, grid: &Grid, id: &str, to: usize) -> GridLayout {
    let mut out = full(layout, grid);
    if let Some(from) = position(&out, id) {
        let entry = out.columns.remove(from);
        out.columns.insert(to.min(out.columns.len()), entry);
    }
    out
}

/// The layout with the column `id` of `grid` given this room. A room of zero is no room: it is `Auto` (the layout text refuses a zero width).
#[must_use]
pub fn widen(layout: &GridLayout, grid: &Grid, id: &str, width: ColumnWidth) -> GridLayout {
    let width = match width {
        ColumnWidth::Fixed(0) | ColumnWidth::Share(0) => ColumnWidth::Auto,
        other => other,
    };
    with(layout, grid, id, |c| c.width = Some(width))
}

/// The grid the person sees: hidden columns gone, the others in the order of the layout (the unnamed ones after them, as they were), the widths
/// the person set. The cells of every row follow the columns; the rows, the window and the variants are as they were.
#[must_use]
pub fn apply(layout: &GridLayout, grid: &Grid) -> Grid {
    let mut order: Vec<usize> = Vec::new();
    for entry in layout.columns.iter().take(MOST_ENTRIES) {
        let found = grid
            .columns
            .iter()
            .position(|c| c.layout_id() == Some(entry.id.as_str()));
        if let Some(at) = found.filter(|at| !order.contains(at)) {
            order.push(at);
        }
    }
    let rest: Vec<usize> = (0..grid.columns.len())
        .filter(|at| !order.contains(at))
        .collect();
    order.extend(rest);
    let setting = |column: &GridColumn| {
        let id = column.layout_id()?;
        layout.columns.iter().find(|c| c.id == id)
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

#[cfg(test)]
mod tests;
