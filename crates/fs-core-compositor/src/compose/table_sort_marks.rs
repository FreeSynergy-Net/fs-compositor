//! The two text marks of a sorted head on the table node: `sort-mark-ascending` and `sort-mark-descending` (`^` and `v` by default), put there only
//! while a column is sorted; the engine draws the mark of the part `sort` as text in the head cell.
//!
//! Pattern: Pure function over the node and the columns; the checked marks come from the component.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_component::grid::{GridColumn, SortOrder};
use fs_core_compositor_component::grid_sort_mark::SortMarks;
use fs_core_engine::{Node, SlotValue};

use super::build::{slot, text};
use super::refusal::ComposeRefusal;

/// The node with the two mark texts when some column is sorted, else as it was.
pub(super) fn sort_mark_slots(
    mut node: Node,
    columns: &[GridColumn],
) -> Result<Node, ComposeRefusal> {
    if columns.iter().any(|c| c.order.is_some()) {
        let marks = SortMarks::default();
        for (name, order) in [
            ("sort-mark-ascending", SortOrder::Ascending),
            ("sort-mark-descending", SortOrder::Descending),
        ] {
            node = node.with_slot(slot(name)?, SlotValue::Text(text(marks.mark(order), name)?));
        }
    }
    Ok(node)
}
