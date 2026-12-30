//! The state of a column drag the engine gets on the table node: `drag-column`, `drag-x` (the raw pointer), `drag-grab`, `drop-index` decided by
//! the middle of the dragged column, and the gap (`gap-x`, `gap-width`).
//!
//! Pattern: Example-based rows over the pure function `compose`.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;
mod table_support;

use fs_core_compositor::compose::compose;
use fs_core_compositor::description::ElementId;
use fs_core_engine::SlotValue;
use table_support::{find, list_of, named_case as named_or_plain, slot_of};

const PLACE: &str = "block:grid";

fn number(node: &fs_core_engine::Node, name: &str) -> i64 {
    match slot_of(node, name) {
        Some(SlotValue::Number(value)) => *value,
        other => panic!("slot {name}: {other:?}"),
    }
}

/// The drop index and the gap the engine gets when `field` is dragged with the pointer at `x`, `grab` pixels right of the left edge of its head.
fn dragged(field: &str, x: i32, grab: i32) -> (i64, i64, i64, Vec<u32>) {
    let mut case = named_or_plain();
    case.menu.head = Some(fs_core_compositor::compose::HeadGesture::Reorder {
        place: ElementId::parse(PLACE).unwrap(),
        field: field.to_owned(),
        at: fs_core_engine::Point { x, y: 50 },
        grab,
    });
    let composed = compose(&case.input()).unwrap();
    let table = find(&composed.scene().root, "table").expect("the table node");
    let widths = list_of(table, "columns")
        .iter()
        .map(|head| head.geometry.width())
        .collect();
    (
        number(table, "drop-index"),
        number(table, "gap-x"),
        number(table, "gap-width"),
        widths,
    )
}

#[test]
fn the_dragged_column_decides_the_drop_place_by_its_own_middle_in_both_directions() {
    // to the right: the column leads the pointer, so the pointer 10 px into the head and the head at 250 puts the middle at 316
    let (drop, gap_x, gap_width, widths) = dragged("title", 260, 10);
    assert_eq!(drop, 1, "between the second and the third column");
    assert_eq!(
        gap_x,
        i64::from(widths[1]),
        "the gap starts where the second column ends (the first left the row)"
    );
    assert_eq!(
        gap_width,
        i64::from(widths[0]),
        "as wide as the dragged column"
    );
    // all the way right: the last place
    assert_eq!(dragged("title", 400, 10).0, 2, "last");
    // the last column to the left: the middle of the dragged column is still right of the first middle
    assert_eq!(
        dragged("progress", 80, 10).0,
        1,
        "between the first and the second"
    );
    assert_eq!(dragged("progress", 0, 10).0, 0, "first");
    let (_, gap_x, _, _) = dragged("progress", 0, 10);
    assert_eq!(gap_x, 0, "the gap is at the left edge");
}

#[test]
fn the_ghost_gets_the_raw_pointer_and_the_grab_at_every_position() {
    for (x, grab) in [(0, 0), (37, 12), (200, 60), (399, 5), (1000, 30), (-50, 8)] {
        let mut case = named_or_plain();
        case.menu.head = Some(fs_core_compositor::compose::HeadGesture::Reorder {
            place: ElementId::parse(PLACE).unwrap(),
            field: "due".to_owned(),
            at: fs_core_engine::Point { x, y: 50 },
            grab,
        });
        let composed = compose(&case.input()).unwrap();
        let table = find(&composed.scene().root, "table").expect("the table node");
        let origin = i64::from(table.geometry.x());
        assert_eq!(
            number(table, "drag-x"),
            i64::from(x) - origin,
            "pointer {x}: raw, not clamped, not at the gap"
        );
        assert_eq!(number(table, "drag-grab"), i64::from(grab));
    }
}
