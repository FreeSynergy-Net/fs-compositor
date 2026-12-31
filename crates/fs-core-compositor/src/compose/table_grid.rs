//! The grid a table block shows: the columns (the binds of the block, and the fields of the records the person added through a layout), the
//! rows in the order of the person's sort, and the person's layout applied.
//!
//! Pattern: Builder (records to a `Grid` value, then the pure layout over it).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_component::grid::{Grid, GridColumn, GridRow, SortOrder};
use fs_core_compositor_component::grid_layout::apply;
use fs_object_grid_layout::{ColumnSetting, GridKey, GridLayout, column_id_fine};

use super::build::Build;
use super::grid_layouts::grid_key;
use super::note::{ComposeNote, NoteCode};
use super::record_block::value_text;
use super::records::Record;
use crate::description::BlockPlace;

/// The setting of a table block that names its grid (the third part of the key of a person's layout).
const GRID_SETTING: &str = "grid";

impl Build<'_> {
    /// The key of the grid the block names (its setting `grid`); none when the block names no grid or the key does not fit.
    pub(super) fn grid_key_of(&self, block: &BlockPlace) -> Option<GridKey> {
        let name = block
            .set
            .iter()
            .find(|setting| setting.name.as_str() == GRID_SETTING)?;
        grid_key(self.description, name.value.as_str())
    }

    /// The layout of the grid the block names: the one this window changed (by a drag), else the one the person set (`grid` setting and the
    /// layout the host handed in). None when the block names no grid, the person set none, or the text cannot be read (a note says so, and the
    /// grid keeps the layout of its program).
    pub(super) fn grid_layout_of(&mut self, block: &BlockPlace) -> Option<GridLayout> {
        let key = self.grid_key_of(block)?;
        let element = self.current.as_ref().map(|(element, _)| element.clone());
        if let Some(changed) = element.as_ref().and_then(|e| self.menu.grid.get(e)) {
            return Some(changed.clone());
        }
        let found = self.settings.grid_layouts.find(&key)?;
        if let Ok(layout) = found {
            return Some(layout);
        }
        if let Some(element) = element {
            let note = ComposeNote::new(NoteCode::LayoutUnreadable, element);
            if !self.notes.contains(&note) {
                self.notes.push(note);
            }
        }
        None
    }

    /// The fields of the records that the block binds no column to and that a layout can name: the person adds one by an entry for it in the
    /// layout (`hidden` or not); until then it is hidden. Sorted by name, at most as many as the table may still have columns.
    pub(super) fn extra_fields(&self, bound: &[&str], records: &[Record]) -> Vec<String> {
        let mut names: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
        for record in records {
            names.extend(
                record
                    .fields
                    .keys()
                    .map(String::as_str)
                    .filter(|name| *name != "id" && column_id_fine(name) && !bound.contains(name)),
            );
        }
        names
            .into_iter()
            .take(self.settings.max_fields.saturating_sub(bound.len()))
            .map(str::to_owned)
            .collect()
    }

    /// The records of the table in the order they are shown: the order of the page, or sorted (the page that is loaded; a longer list is sorted through the read word later, see the cards) by the column the person pressed (a stable sort:
    /// numbers by value when both cells are numbers, else the text without regard to case; an empty cell comes last). The numbers are the places
    /// of the records in the page, so a row keeps its record.
    pub(super) fn table_order(&self, fields: &[&str], records: &[Record]) -> Vec<usize> {
        let mut order: Vec<usize> = (0..records.len()).collect();
        let choice = self
            .current
            .as_ref()
            .and_then(|(element, _)| self.menu.sort.get(element));
        if let Some(choice) = choice.filter(|c| fields.contains(&c.field.as_str())) {
            order.sort_by(|left, right| {
                let one = value_text(records[*left].fields.get(choice.field.as_str()));
                let other = value_text(records[*right].fields.get(choice.field.as_str()));
                let by = compare_cells(&one, &other);
                if choice.descending && !one.is_empty() && !other.is_empty() {
                    by.reverse()
                } else {
                    by
                }
            });
        }
        order
    }

    /// The grid of the table before a person's layout: a column per field (the first `bound` are the binds of the block, the rest the fields a
    /// person may add; named by the field when the field name is a layout id, sortable, with the order mark of the sorted one), a row per
    /// record in `order` (its key is the number of the record in the page, so the row finds its record again after the layout moved the columns
    /// or the sort moved the rows).
    pub(super) fn table_grid(
        &mut self,
        fields: &[&str],
        bound: usize,
        records: &[Record],
        order: &[usize],
    ) -> Grid {
        let choice = self
            .current
            .as_ref()
            .and_then(|(element, _)| self.menu.sort.get(element))
            .cloned();
        let mut grid = Grid::default();
        for (at, path) in fields.iter().enumerate() {
            // the label of a field nobody binds is looked up when it is shown (a hidden field must not note a missing text)
            let label = if at < bound {
                self.field_label(path)
            } else {
                (*path).to_owned()
            };
            let mut column = GridColumn::new(label);
            column.id = Some((*path).to_owned());
            column.sortable = true;
            if let Some(choice) = choice.as_ref().filter(|c| c.field == *path) {
                column.order = Some(if choice.descending {
                    SortOrder::Descending
                } else {
                    SortOrder::Ascending
                });
            }
            grid.columns.push(column);
        }
        for at in order {
            let cells = fields
                .iter()
                .map(|path| value_text(records[*at].fields.get(*path)))
                .collect();
            grid.rows.push(GridRow {
                key: at.to_string(),
                cells,
                ..GridRow::default()
            });
        }
        grid
    }

    /// Notes that the table at the current place can have its columns changed by the person: its key, the grid before the layout and the layout
    /// that made it. A block that names no grid cannot.
    pub(super) fn note_table(
        &mut self,
        block: &BlockPlace,
        grid: Grid,
        layout: GridLayout,
        node: fs_core_engine::NodeId,
        copy: super::columns::CopyFacts,
    ) {
        let least = self.settings.min_column_width;
        let (Some(key), Some((element, _))) = (self.grid_key_of(block), self.current.clone())
        else {
            return;
        };
        self.tables.insert(
            element,
            super::columns::TableFacts {
                key,
                grid,
                layout,
                node,
                least,
                copy,
            },
        );
    }

    /// The grid as the person sees it: the layout applied; a field the person has not added (no entry in the layout) stays hidden. The layout
    /// that made the grid (the hidden fields included) comes with it.
    pub(super) fn person_layout(
        &mut self,
        layout: Option<&GridLayout>,
        grid: Grid,
        extras: &[String],
    ) -> (Grid, GridLayout) {
        let Some(layout) = layout else {
            return (grid, GridLayout::default());
        };
        let mut effective = layout.clone();
        for extra in extras {
            if !effective.columns.iter().any(|entry| &entry.id == extra) {
                effective.columns.push(ColumnSetting {
                    hidden: true,
                    ..ColumnSetting::new(extra.as_str())
                });
            }
        }
        let mut seen = apply(&effective, &grid);
        // an added field shows its label text now (a field that stays hidden never looked it up)
        for column in &mut seen.columns {
            if let Some(id) = column.id.clone().filter(|id| extras.contains(id)) {
                column.label = self.field_label(&id);
            }
        }
        (seen, effective)
    }
}

/// How two cells of a column compare: a TOTAL order, so a sort never panics on the cells of the records. Numbers come first, by value; then the
/// texts, without regard to case (the plain text breaks a tie, so the order is the same on every run); an empty cell comes after every other.
fn compare_cells(one: &str, other: &str) -> std::cmp::Ordering {
    let class = |cell: &str| -> (u8, Option<f64>) {
        if cell.is_empty() {
            (2, None)
        } else if let Ok(number) = cell.trim().parse::<f64>() {
            (0, Some(number))
        } else {
            (1, None)
        }
    };
    let ((rank_one, number_one), (rank_other, number_other)) = (class(one), class(other));
    rank_one
        .cmp(&rank_other)
        .then_with(|| match (number_one, number_other) {
            (Some(left), Some(right)) => left.total_cmp(&right).then_with(|| one.cmp(other)),
            _ => one
                .to_lowercase()
                .cmp(&other.to_lowercase())
                .then_with(|| one.cmp(other)),
        })
}
