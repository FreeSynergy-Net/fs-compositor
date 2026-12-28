//! A block that lists its records in ONE list slot `items`: one item node per record (at most 200), the slots filled from the field
//! binds as an item is, plus the flag `disabled` (true unless the block binds a command, the tick's command) and, on a disabled item when the block's `text`
//! key has a message, the text slot `reason`. No item children and no paging slots.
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
        let bound = block
            .binds
            .iter()
            .any(|bind| matches!(bind.from, BindFrom::Command(_)));
        let item_block = self.settings.item_block.clone();
        let item_block = self.named(&item_block)?;
        let mut items = Vec::new();
        for record in records.iter().take(self.settings.max_items) {
            let mut item = Node::new(self.id(), item_block.clone(), area.geometry()?);
            for bind in &block.binds {
                let BindFrom::Field { path, .. } = &bind.from else {
                    continue;
                };
                if let Some(value) = shown(record.fields.get(path.as_str()), path.as_str())? {
                    item = item.with_slot(bind.slot.clone(), value);
                }
            }
            item = item.with_slot(slot("disabled")?, SlotValue::Flag(!bound));
            if let Some(reason) = reason.as_ref().filter(|_| !bound) {
                item = item.with_slot(slot("reason")?, SlotValue::Text(text(reason, "reason")?));
            }
            items.push(item);
        }
        Ok(node.with_slot(slot("items")?, SlotValue::List(items)))
    }
}
