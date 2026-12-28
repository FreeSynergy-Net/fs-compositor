//! A block that shows ONE record (a detail page): the first record of its source sets the slots of the block's own node (`title`,
//! `summary`, `state`, ...), and the binds of the slot `fields` become ONE list slot with one item node per bind, in `nth` order, each
//! with the text slots `label` (the field name) and `value` (the displayed value). No item children and no paging slots.
//!
//! Pattern: Builder (a record to the slots of one node).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine_contract::{Node, PictureName, SlotValue};

use super::build::{Build, slot, text};
use super::layout::Rect;
use super::records::{Field, Record};
use super::refusal::ComposeRefusal;
use crate::description::{Bind, BindFrom, BlockPlace};

/// The slot that holds the list of field rows.
const FIELDS_SLOT: &str = "fields";

/// At most this many field rows are taken.
const FIELDS_LIMIT: usize = 64;

/// The slot value a field shows on the node itself; `None` for a missing field.
pub(super) fn shown(
    field: Option<&Field>,
    name: &str,
) -> Result<Option<SlotValue>, ComposeRefusal> {
    Ok(match field {
        Some(Field::Text(value)) => Some(SlotValue::Text(text(value, name)?)),
        Some(Field::Number(number)) => Some(SlotValue::Number(*number)),
        Some(Field::Flag(flag)) => Some(SlotValue::Flag(*flag)),
        Some(Field::Secret) => Some(SlotValue::Masked),
        // A name the contract refuses leaves the slot unset.
        Some(Field::Picture(name)) => PictureName::parse(name).ok().map(SlotValue::Picture),
        None => None,
    })
}

/// The displayed value of a field as text: a secret and a missing field are empty.
fn value_text(field: Option<&Field>) -> String {
    match field {
        Some(Field::Text(value)) => value.clone(),
        Some(Field::Number(number)) => number.to_string(),
        Some(Field::Flag(flag)) => flag.to_string(),
        Some(Field::Picture(name)) => name.clone(),
        Some(Field::Secret) | None => String::new(),
    }
}

pub(super) fn field_path(bind: &Bind) -> Option<&str> {
    match &bind.from {
        BindFrom::Field { path, .. } => Some(path.as_str()),
        _ => None,
    }
}

impl Build<'_> {
    /// Sets the slots of `node` from `record` as the binds of `block` say.
    pub(super) fn record_slots(
        &mut self,
        mut node: Node,
        block: &BlockPlace,
        record: &Record,
        area: Rect,
    ) -> Result<Node, ComposeRefusal> {
        let mut rows: Vec<(u32, &str)> = Vec::new();
        for bind in &block.binds {
            let Some(path) = field_path(bind) else {
                continue;
            };
            if bind.slot.as_str() == FIELDS_SLOT {
                rows.push((bind.nth, path));
            } else if let Some(value) = shown(record.fields.get(path), path)? {
                node = node.with_slot(bind.slot.clone(), value);
            }
        }
        if rows.is_empty() {
            return Ok(node);
        }
        let items = self.field_rows(rows, record, area, FIELDS_LIMIT)?;
        Ok(node.with_slot(slot(FIELDS_SLOT)?, SlotValue::List(items)))
    }

    /// One item node per field row in `nth` order (at most `limit`), each with the text slots `label` (the field name) and `value` (the
    /// displayed value).
    pub(super) fn field_rows(
        &mut self,
        mut rows: Vec<(u32, &str)>,
        record: &Record,
        area: Rect,
        limit: usize,
    ) -> Result<Vec<Node>, ComposeRefusal> {
        rows.sort_by_key(|(nth, _)| *nth);
        let item_block = self.settings.item_block.clone();
        let item_block = self.named(&item_block)?;
        let mut items = Vec::new();
        for (_, path) in rows.into_iter().take(limit) {
            let value = value_text(record.fields.get(path));
            let item = Node::new(self.id(), item_block.clone(), area.geometry()?)
                .with_slot(slot("label")?, SlotValue::Text(text(path, "label")?))
                .with_slot(slot("value")?, SlotValue::Text(text(&value, path)?));
            items.push(item);
        }
        Ok(items)
    }
}
