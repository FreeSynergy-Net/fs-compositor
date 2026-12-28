//! A block that lists its records in ONE list slot `items`: one item node per record (at most 200), the slots filled from the field
//! binds as an item is, plus the flag `disabled` (always true for now) and, when the block's `text` key has a message, the text slot
//! `reason`. No item children and no paging slots.
//!
//! Pattern: Builder (records to the rows of one list slot).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine_contract::{Node, SlotValue};

use super::build::{Build, slot, text};
use super::layout::Rect;
use super::record_block::shown;
use super::records::Record;
use super::refusal::ComposeRefusal;
use crate::description::{BindFrom, BlockPlace};

/// At most this many items are taken.
const ITEMS_LIMIT: usize = 200;

impl Build<'_> {
    /// Sets the list slot `items` of `node` from `records`.
    pub(super) fn record_list(
        &mut self,
        node: Node,
        block: &BlockPlace,
        records: &[Record],
        area: Rect,
    ) -> Result<Node, ComposeRefusal> {
        let reason = block
            .text
            .as_ref()
            .and_then(|key| self.message(key))
            .map(str::to_owned);
        let item_block = self.settings.item_block.clone();
        let item_block = self.named(&item_block)?;
        let mut items = Vec::new();
        for record in records.iter().take(ITEMS_LIMIT) {
            let mut item = Node::new(self.id(), item_block.clone(), area.geometry()?);
            for bind in &block.binds {
                let BindFrom::Field { path, .. } = &bind.from else {
                    continue;
                };
                if let Some(value) = shown(record.fields.get(path.as_str()), path.as_str())? {
                    item = item.with_slot(bind.slot.clone(), value);
                }
            }
            item = item.with_slot(slot("disabled")?, SlotValue::Flag(true));
            if let Some(reason) = &reason {
                item = item.with_slot(slot("reason")?, SlotValue::Text(text(reason, "reason")?));
            }
            items.push(item);
        }
        Ok(node.with_slot(slot("items")?, SlotValue::List(items)))
    }
}
