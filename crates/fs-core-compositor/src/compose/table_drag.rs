//! The state of a column drag for the engine: while a head is dragged, the table node carries `drag-column` (the place of the dragged head
//! among the column nodes), `drag-x` (the pointer, raw, relative to the left edge of the table), `drag-grab` (how far inside the head the pointer was when it went down: the ghost stands at `drag-x` minus `drag-grab`) and `drop-index` (the place the column would get among
//! the columns if it were dropped now). The columns themselves stay where they are; the engine draws the title under the pointer, the drop
//! marker and the preview from the column nodes and these three numbers. While a border is dragged, the table node carries `resize-column` and
//! `resize-width` (the width the column has now), so the engine can show the state while the pointer is down.
//!
//! Pattern: Value object (the three numbers) worked out from the widths of the drawn heads.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{Node, SlotValue};

use super::build::slot;
use super::menu::HeadGesture;
use super::refusal::ComposeRefusal;
use crate::description::ElementId;

/// The drop place of a column whose middle is at `middle_doubled` / 2: the number of the other columns whose middle is left of it (both middles
/// doubled, so an odd width loses no half pixel; the same rule as `Composed::reordered_layout`). `lefts` and `widths` are the heads as drawn;
/// `dragged` is the place of the dragged head among them.
pub(super) fn drop_index(
    lefts: &[i32],
    widths: &[u32],
    dragged: usize,
    middle_doubled: i64,
) -> usize {
    lefts
        .iter()
        .zip(widths)
        .enumerate()
        .filter(|(at, _)| *at != dragged)
        .filter(|(_, (left, width))| i64::from(**left) * 2 + i64::from(**width) < middle_doubled)
        .count()
}

/// Sets the three drag slots on the table node `node` when the window holds a column drag of this table: `ids` are the layout ids of the
/// column nodes, `lefts` and `widths` their drawn places, `origin` the left edge of the table.
pub(super) fn drag_slots(
    node: Node,
    held: Option<&HeadGesture>,
    place: &ElementId,
    heads: (&[Option<&str>], &[i32], &[u32]),
    origin: i32,
) -> Result<Node, ComposeRefusal> {
    let (ids, lefts, widths) = heads;
    if let Some(HeadGesture::Resize {
        place: held_place,
        field,
        ..
    }) = held
    {
        // a border drag: the column and the width it has now, so the engine can show the state while the pointer is down
        let Some(column) = ids.iter().position(|id| *id == Some(field.as_str())) else {
            return Ok(node);
        };
        if held_place != place {
            return Ok(node);
        }
        let width = widths.get(column).copied().unwrap_or(0);
        return Ok(node
            .with_slot(
                slot("resize-column")?,
                SlotValue::Number(i64::try_from(column).unwrap_or(i64::MAX)),
            )
            .with_slot(slot("resize-width")?, SlotValue::Number(i64::from(width))));
    }
    let Some(HeadGesture::Reorder {
        place: held_place,
        field,
        at,
        grab,
    }) = held
    else {
        return Ok(node);
    };
    let Some(column) = ids.iter().position(|id| *id == Some(field.as_str())) else {
        return Ok(node);
    };
    if held_place != place {
        return Ok(node);
    }
    let number = |value: usize| SlotValue::Number(i64::try_from(value).unwrap_or(i64::MAX));
    // the dragged column stands where the pointer minus the grab is; its middle decides where it would land
    let own = i64::from(widths.get(column).copied().unwrap_or(0));
    let middle_doubled = (i64::from(at.x) - i64::from(*grab)) * 2 + own;
    let drop = drop_index(lefts, widths, column, middle_doubled);
    // the gap: where the dragged column would stand among the others, and as wide as it is
    let first = lefts.first().copied().unwrap_or(origin);
    let before: i64 = widths
        .iter()
        .enumerate()
        .filter(|(index, _)| *index != column)
        .take(drop)
        .map(|(_, width)| i64::from(*width))
        .sum();
    let gap_x = i64::from(first) - i64::from(origin) + before;
    Ok(node
        .with_slot(slot("drag-column")?, number(column))
        .with_slot(
            slot("drag-x")?,
            // the raw pointer relative to the table: never clamped and never moved to the gap
            SlotValue::Number(i64::from(at.x) - i64::from(origin)),
        )
        .with_slot(slot("drag-grab")?, SlotValue::Number(i64::from(*grab)))
        .with_slot(slot("drop-index")?, number(drop))
        .with_slot(slot("gap-x")?, SlotValue::Number(gap_x))
        .with_slot(slot("gap-width")?, SlotValue::Number(own)))
}

impl super::build::Build<'_> {
    /// The drag slots of the table node `node` (see [`drag_slots`]) and, while a column is sorted, the text marks of a sorted head (`sort_mark_slots`):
    /// `grid_columns` are the columns as drawn and `heads` their nodes.
    pub(super) fn with_drag_slots(
        &self,
        node: Node,
        grid_columns: &[fs_core_compositor_component::grid::GridColumn],
        heads: &[Node],
        area: super::layout::Rect,
    ) -> Result<Node, ComposeRefusal> {
        let node = super::table_sort_marks::sort_mark_slots(node, grid_columns)?;
        let Some((place, _)) = self.current.as_ref() else {
            return Ok(node);
        };
        let ids: Vec<Option<&str>> = grid_columns.iter().map(|c| c.layout_id()).collect();
        let lefts: Vec<i32> = heads.iter().map(|head| head.geometry.x()).collect();
        let widths: Vec<u32> = heads.iter().map(|head| head.geometry.width()).collect();
        drag_slots(
            node,
            self.menu.head.as_ref(),
            place,
            (&ids, &lefts, &widths),
            area.x,
        )
    }
}
