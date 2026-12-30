//! A block that shows its records as a table: the text slot `caption` (the block's `title` message), the list slot `columns` (one item
//! node per bind of the slot `cells` in `nth` order, at most the field cap, with the text slot `label` = the field name) and the list slot
//! `rows` (one item node per record, at most the item cap and the cell ceiling of the whole table (rows are cut first), each with the list slot `cells` of one node per column holding the text slot
//! `label` = the displayed value). No item children and no paging slots.
//!
//! Pattern: Builder (records to the column and row lists of one node).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_component::grid::{Grid, GridColumn, GridRow};
use fs_core_compositor_component::grid_layout::apply;
use fs_core_engine::{BlockName, Node, NodeState, SlotValue, StateFlag};

use super::build::{Build, slot, text};
use super::grid_layouts::grid_key;
use super::layout::Rect;
use super::note::{ComposeNote, NoteCode};
use super::record_block::{field_path, value_text};
use super::records::Record;
use super::refusal::ComposeRefusal;
use super::settings::ComposeSettings;
use super::settings_caps::CELLS_CODE_CEILING;
use crate::description::BlockPlace;

/// The slot of a bind that makes a column.
const CELLS_SLOT: &str = "cells";
/// The setting of a table block that names its grid (the third part of the key of a person's layout).
const GRID_SETTING: &str = "grid";

impl Build<'_> {
    /// Sets the slots `caption`, `columns` and `rows` of `node` from `records`.
    pub(super) fn table_block(
        &mut self,
        mut node: Node,
        block: &BlockPlace,
        records: &[Record],
        area: Rect,
    ) -> Result<Node, ComposeRefusal> {
        if let Some(shown) = block.title.as_ref().and_then(|key| self.message(key)) {
            node = node.with_slot(slot("caption")?, SlotValue::Text(text(shown, "caption")?));
        }
        let mut paths: Vec<(u32, &str)> = block
            .binds
            .iter()
            .filter(|bind| bind.slot.as_str() == CELLS_SLOT)
            .filter_map(|bind| field_path(bind).map(|path| (bind.nth, path)))
            .collect();
        paths.sort_by_key(|(nth, _)| *nth);
        paths.truncate(self.settings.max_fields);
        let item_block = self.settings.item_block.clone();
        let item_block = self.named(&item_block)?;
        let shown = records
            .len()
            .min(rows_allowed(self.settings.max_items, paths.len()));
        let grid = self.table_grid(&paths, &records[..shown]);
        let grid = self.person_layout(block, grid);
        let mut columns = Vec::new();
        for column in &grid.columns {
            columns.push(
                Node::new(self.id(), item_block.clone(), area.geometry()?).with_slot(
                    slot("label")?,
                    SlotValue::Text(text(&column.label, "label")?),
                ),
            );
        }
        let mut rows = Vec::new();
        for grid_row in &grid.rows {
            let mut cells = Vec::new();
            for value in &grid_row.cells {
                cells.push(
                    Node::new(self.id(), item_block.clone(), area.geometry()?)
                        .with_slot(slot("label")?, SlotValue::Text(text(value, "cell")?)),
                );
            }
            // each row has its own place below the header row, as a list item has, so that an engine can hit-test it
            let offset = self
                .settings
                .item_height
                .saturating_mul(u32::try_from(rows.len() + 1).unwrap_or(u32::MAX));
            let place = Rect {
                y: area.y + i32::try_from(offset).unwrap_or(i32::MAX),
                height: self.settings.item_height,
                ..area
            };
            let mut row = Node::new(self.id(), item_block.clone(), place.geometry()?)
                .with_slot(slot(CELLS_SLOT)?, SlotValue::List(cells));
            // a row that shows a record is an item like a list item: a press on it selects the record (the engine reports the row node)
            let record = grid_row
                .key
                .parse::<usize>()
                .ok()
                .and_then(|at| records.get(at));
            if let Some(id) = record.and_then(|record| record.id.as_ref()) {
                self.items.insert(row.id, id.clone());
                if self.menu.selection.as_ref() == Some(id) {
                    row = row.with_state(NodeState::default().with(StateFlag::Selected));
                }
            }
            rows.push(row);
        }
        Ok(node
            .with_slot(slot("columns")?, SlotValue::List(columns))
            .with_slot(slot("rows")?, SlotValue::List(rows)))
    }

    /// The grid of the table before a person's layout: a column per bind (named by its field when the field name is a layout id), a row per
    /// record (its key is the number of the record in the page, so the row finds its record again after the layout moved the columns).
    fn table_grid(&mut self, paths: &[(u32, &str)], records: &[Record]) -> Grid {
        let mut grid = Grid::default();
        for (_, path) in paths {
            let mut column = GridColumn::new(self.field_label(path));
            column.id = Some((*path).to_owned());
            grid.columns.push(column);
        }
        for (at, record) in records.iter().enumerate() {
            let cells = paths
                .iter()
                .map(|(_, path)| value_text(record.fields.get(*path)))
                .collect();
            grid.rows.push(GridRow {
                key: at.to_string(),
                cells,
                ..GridRow::default()
            });
        }
        grid
    }

    /// The grid as the person sees it: the layout the person set for the grid the block names (its setting `grid`) applied; the grid as it is when
    /// the block names none, the person set none, or the text cannot be read (a note says so).
    fn person_layout(&mut self, block: &BlockPlace, grid: Grid) -> Grid {
        let Some(name) = block
            .set
            .iter()
            .find(|setting| setting.name.as_str() == GRID_SETTING)
        else {
            return grid;
        };
        let Some(key) = grid_key(self.description, name.value.as_str()) else {
            return grid;
        };
        match self.settings.grid_layouts.find(&key) {
            None => grid,
            Some(Ok(layout)) => apply(&layout, &grid),
            Some(Err(_)) => {
                if let Some((element, _)) = self.current.clone() {
                    let note = ComposeNote::new(NoteCode::LayoutUnreadable, element);
                    if !self.notes.contains(&note) {
                        self.notes.push(note);
                    }
                }
                grid
            }
        }
    }
}

impl ComposeSettings {
    /// With the blocks that show their records as a table (slots `caption`, `columns`, `rows`) instead of item children. Default: `table`.
    #[must_use]
    pub fn with_table_blocks(mut self, blocks: Vec<BlockName>) -> Self {
        self.table_blocks = blocks;
        self
    }
}

/// The rows a table may show: at most the item cap, and never more cells (rows times columns) than the code ceiling; rows are cut first.
fn rows_allowed(max_items: usize, columns: usize) -> usize {
    max_items.min(CELLS_CODE_CEILING / columns.max(1))
}

#[cfg(test)]
mod tests {
    use super::{CELLS_CODE_CEILING, rows_allowed};

    #[test]
    fn rows_are_cut_first_at_the_cell_ceiling() {
        assert_eq!(
            rows_allowed(200, 3),
            200,
            "the item cap rules a small table"
        );
        assert_eq!(rows_allowed(4096, 64), 1024, "64 columns leave 1024 rows");
        assert_eq!(
            rows_allowed(4096, 0),
            4096,
            "no column is no division by zero"
        );
        assert!(
            rows_allowed(4096, 64) * 64 <= CELLS_CODE_CEILING,
            "the ceiling holds"
        );
    }
}
