//! The copy of a grid: which cell a right click is on, and the text of a copy of that cell, its row or its column. The text is built ONLY from
//! what was composed for this window (the grid the person sees: layout applied, the rows that are drawn), cleaned and joined by the one
//! checker of the component (`grid_copy`); a field that holds a secret is never part of it.
//!
//! Pattern: Pure queries over the composed window (facts in, text out).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_component::grid_copy::join;
use fs_core_compositor_component::grid_layout;
use fs_core_engine::Point;

use super::columns::TableFacts;
use super::records::Record;
use super::routes::Composed;
use crate::description::ElementId;

/// What a copy takes from a table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyScope {
    /// The one cell under the pointer.
    Cell,
    /// Every cell of its row, the columns in the order drawn.
    Row,
    /// Every cell of its column, the rows in the order drawn.
    Column,
}

/// The cell a pointer is on: the table, the key of the row and the field of the column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CellHit {
    /// The table.
    pub place: ElementId,
    /// The key of the row (the record).
    pub row: String,
    /// The field of the column.
    pub field: String,
}

impl Composed {
    /// The drawn cell of a table that stands at this point, if any.
    #[must_use]
    pub fn cell_hit(&self, point: Point) -> Option<CellHit> {
        self.tables.iter().find_map(|(place, facts)| {
            facts.copy.cells.iter().find_map(|cell| {
                let (x, y, width, height) = cell.rect;
                let inside = point.x >= x
                    && point.y >= y
                    && i64::from(point.x) < i64::from(x) + i64::from(width)
                    && i64::from(point.y) < i64::from(y) + i64::from(height);
                inside.then(|| CellHit {
                    place: place.clone(),
                    row: cell.row.clone(),
                    field: cell.field.clone(),
                })
            })
        })
    }

    /// The text of a copy of the cell of row `row` and field `field` of the table `place`, its whole row or its whole column. None when the table
    /// is not a grid, the cell is not there, the field holds a secret (a cell copy) or nothing is left to copy.
    #[must_use]
    pub fn copy_text(
        &self,
        place: &ElementId,
        row: &str,
        field: &str,
        scope: CopyScope,
    ) -> Option<String> {
        self.tables.get(place)?.copy_text(row, field, scope)
    }
}

impl TableFacts {
    /// The text of a copy of the cell of row `row` and field `field`, its whole row or its whole column (see [`Composed::copy_text`]).
    pub(crate) fn copy_text(&self, row: &str, field: &str, scope: CopyScope) -> Option<String> {
        let seen = grid_layout::apply(&self.layout, &self.grid);
        let at = seen
            .columns
            .iter()
            .position(|column| column.layout_id() == Some(field))?;
        let secret = |index: usize| {
            seen.columns
                .get(index)
                .and_then(fs_core_compositor_component::grid::GridColumn::layout_id)
                .is_some_and(|id| self.copy.secret.iter().any(|s| s == id))
        };
        let cell = |cells: &[String], index: usize| {
            (!secret(index))
                .then(|| cells.get(index).cloned())
                .flatten()
        };
        let rows: Vec<Vec<Option<String>>> = match scope {
            CopyScope::Cell => {
                let found = seen.rows.iter().find(|r| r.key == row)?;
                vec![vec![cell(&found.cells, at)]]
            }
            CopyScope::Row => {
                let found = seen.rows.iter().find(|r| r.key == row)?;
                vec![
                    (0..seen.columns.len())
                        .map(|i| cell(&found.cells, i))
                        .collect(),
                ]
            }
            CopyScope::Column => {
                // the title of the column is the first line, so a pasted column says what it holds
                let title = seen.columns.get(at).map(|column| column.label.clone());
                std::iter::once(vec![title])
                    .chain(seen.rows.iter().map(|r| vec![cell(&r.cells, at)]))
                    .collect()
            }
        };
        let text = join(&rows);
        // a column copy with every cell left out (a secret column) is only its title: nothing to copy
        let empty = !rows
            .iter()
            .skip(usize::from(scope == CopyScope::Column))
            .flatten()
            .any(Option::is_some);
        (!text.is_empty() && !empty).then_some(text)
    }
}

/// The fields (of those shown or hideable in the table) that hold a secret in at least one record: a copy never takes their cells.
pub(super) fn secret_fields(fields: &[&str], records: &[Record]) -> Vec<String> {
    fields
        .iter()
        .filter(|field| {
            records.iter().any(|record| {
                matches!(
                    record.fields.get(**field),
                    Some(super::records::Field::Secret)
                )
            })
        })
        .map(|field| (*field).to_owned())
        .collect()
}
