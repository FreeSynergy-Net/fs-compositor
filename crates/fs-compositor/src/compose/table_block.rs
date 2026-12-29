//! A block that shows its records as a table: the text slot `caption` (the block's `title` message), the list slot `columns` (one item
//! node per bind of the slot `cells` in `nth` order, at most the field cap, with the text slot `label` = the field name) and the list slot
//! `rows` (one item node per record, at most the item cap and the cell ceiling of the whole table (rows are cut first), each with the list slot `cells` of one node per column holding the text slot
//! `label` = the displayed value). No item children and no paging slots.
//!
//! Pattern: Builder (records to the column and row lists of one node).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{BlockName, Node, NodeState, SlotValue, StateFlag};

use super::build::{Build, slot, text};
use super::layout::Rect;
use super::record_block::{field_path, value_text};
use super::records::Record;
use super::refusal::ComposeRefusal;
use super::settings::ComposeSettings;
use super::settings_caps::CELLS_CODE_CEILING;
use crate::description::BlockPlace;

/// The slot of a bind that makes a column.
const CELLS_SLOT: &str = "cells";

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
        let mut columns = Vec::new();
        for (_, path) in &paths {
            let shown = self.field_label(path);
            columns.push(
                Node::new(self.id(), item_block.clone(), area.geometry()?)
                    .with_slot(slot("label")?, SlotValue::Text(text(&shown, "label")?)),
            );
        }
        let mut rows = Vec::new();
        for record in records
            .iter()
            .take(rows_allowed(self.settings.max_items, paths.len()))
        {
            let mut cells = Vec::new();
            for (_, path) in &paths {
                let value = value_text(record.fields.get(*path));
                cells.push(
                    Node::new(self.id(), item_block.clone(), area.geometry()?)
                        .with_slot(slot("label")?, SlotValue::Text(text(&value, path)?)),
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
            if let Some(id) = &record.id {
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
