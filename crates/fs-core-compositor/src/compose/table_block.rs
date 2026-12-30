//! A block that shows its records as a table: the text slot `caption` (the block's `title` message), the list slot `columns` (one item
//! node per bind of the slot `cells` in `nth` order, at most the field cap, with the text slot `label` = the field name) and the list slot
//! `rows` (one item node per record, at most the item cap and the cell ceiling of the whole table (rows are cut first), each with the list slot `cells` of one node per column holding the text slot
//! `label` = the displayed value). No item children and no paging slots.
//!
//! Pattern: Builder (records to the column and row lists of one node).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{BlockName, Node, NodeState, SlotValue, StateFlag};

use fs_core_compositor_component::grid::GridColumn;
use fs_object_grid_layout::ColumnWidth;

use super::build::{Build, slot, text};
use super::layout::Rect;
use super::pointer::Head;
use super::record_block::field_path;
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
        let layout = self.grid_layout_of(block);
        let bound: Vec<&str> = paths.iter().map(|(_, path)| *path).collect();
        // a person may add the fields of the object that the block binds no column to, through a layout of the grid
        let extras = if layout.is_some() {
            self.extra_fields(&bound, records)
        } else {
            Vec::new()
        };
        let fields: Vec<&str> = bound
            .iter()
            .copied()
            .chain(extras.iter().map(String::as_str))
            .collect();
        let order = self.table_order(&fields, records);
        let shown = order
            .len()
            .min(rows_allowed(self.settings.max_items, fields.len()));
        let grid = self.table_grid(&fields, bound.len(), records, &order[..shown]);
        let before = grid.clone();
        let (grid, effective) = self.person_layout(layout.as_ref(), grid, &extras);
        self.note_table(block, before, effective);
        let columns = self.head_nodes(&grid.columns, &item_block, area)?;
        let mut rows = Vec::new();
        for grid_row in &grid.rows {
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
            // a cell stands under the head of its column: the same left edge and width, the height of the row
            let mut cells = Vec::new();
            for (value, head) in grid_row.cells.iter().zip(&columns) {
                let cell = Rect {
                    x: head.geometry.x(),
                    width: head.geometry.width(),
                    ..place
                };
                cells.push(
                    Node::new(self.id(), item_block.clone(), cell.geometry()?)
                        .with_slot(slot("label")?, SlotValue::Text(text(value, "cell")?)),
                );
            }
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

    /// The nodes of the heads of the columns, each at its own place (the width the column is drawn at, one item high), with the order mark of the
    /// sorted one; every head of a column that has a field can be pressed to sort by it.
    fn head_nodes(
        &mut self,
        grid_columns: &[GridColumn],
        item_block: &BlockName,
        area: Rect,
    ) -> Result<Vec<Node>, ComposeRefusal> {
        let place = self.current.as_ref().map(|(element, _)| element.clone());
        let head_height = self.settings.item_height;
        let widths = column_widths(grid_columns, area.width);
        let mut left = area.x;
        let mut columns = Vec::new();
        for (column, width) in grid_columns.iter().zip(widths) {
            let head = Rect {
                x: left,
                width,
                height: head_height,
                ..area
            };
            left = left.saturating_add(i32::try_from(width).unwrap_or(i32::MAX));
            let mut node = Node::new(self.id(), item_block.clone(), head.geometry()?).with_slot(
                slot("label")?,
                SlotValue::Text(text(&column.label, "label")?),
            );
            if let Some(order) = column.order {
                node = node.with_slot(
                    slot("order")?,
                    SlotValue::Text(text(order.word(), "order")?),
                );
            }
            if let (Some(place), Some(field)) = (&place, column.id.as_deref()) {
                self.heads.insert(
                    node.id,
                    Head {
                        place: place.clone(),
                        field: field.to_owned(),
                        rect: (head.x, head.y, head.width, head.height),
                    },
                );
            }
            columns.push(node);
        }
        Ok(columns)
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

/// The width of each column of a table `total` wide: a fixed column keeps its pixels (never more than is left), the other columns share what is left
/// by weight (a share by its number, a column that takes what its words need counts as one), and the last column takes the remainder of the
/// division. The head cell of a column has exactly this width, so a press lands on the column that is drawn there.
fn column_widths(columns: &[GridColumn], total: u32) -> Vec<u32> {
    let mut left = total;
    let mut weights: Vec<u64> = Vec::with_capacity(columns.len());
    let mut fixed: Vec<Option<u32>> = Vec::with_capacity(columns.len());
    for column in columns {
        match column.width {
            ColumnWidth::Fixed(pixels) => {
                let pixels = u32::from(pixels).min(left);
                left -= pixels;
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
            None if at == last => total - used,
            None => u32::try_from(u64::from(left) * weight / sum.max(1)).unwrap_or(0),
        };
        used = used.saturating_add(width);
        out.push(width);
    }
    out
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
