//! A table keeps every column at least as wide as a column may be; when the columns together are wider than the table it scrolls sideways
//! (offset, total and visible width as slots, the heads and cells moved left), and the rows that do not fit below the heads scroll like the
//! items of a list.
//!
//! Pattern: Example-based rows over the pure function `compose`.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;
mod table_support;

use compose_support::Case;
use fs_core_compositor::compose::compose;
use fs_core_compositor::description::ElementId;
use fs_core_engine::SlotValue;
use table_support::{case, find, label, list_of, slot_of};

const PLACE: &str = "block:grid";

fn narrow() -> Case {
    let mut case = case();
    case.size = compose_support::size(100, 400);
    case
}

fn number(node: &fs_core_engine::Node, name: &str) -> i64 {
    match slot_of(node, name) {
        Some(SlotValue::Number(value)) => *value,
        other => panic!("slot {name}: {other:?}"),
    }
}

fn head_lefts(case: &Case) -> Vec<i32> {
    let composed = compose(&case.input()).unwrap();
    let table = find(&composed.scene().root, "table").expect("the table node");
    list_of(table, "columns")
        .iter()
        .map(|head| head.geometry.x())
        .collect()
}

#[test]
fn no_column_is_narrower_than_the_least_a_column_may_be() {
    let composed = compose(&narrow().input()).unwrap();
    let table = find(&composed.scene().root, "table").expect("the table node");
    for head in list_of(table, "columns") {
        assert!(
            head.geometry.width() >= fs_object_grid_layout::MIN_PX,
            "a head is {} wide",
            head.geometry.width()
        );
    }
    assert!(
        number(table, "width-total") > number(table, "width-visible"),
        "the columns pass the table"
    );
    assert_eq!(number(table, "scroll-x"), 0, "not scrolled yet");
}

#[test]
fn a_table_that_fits_has_no_sideways_slots() {
    let composed = compose(&case().input()).unwrap();
    let table = find(&composed.scene().root, "table").expect("the table node");
    assert!(slot_of(table, "width-total").is_none(), "nothing to scroll");
}

#[test]
fn the_heads_move_left_by_the_offset_and_never_past_the_end() {
    let mut scrolled = narrow();
    let place = ElementId::parse(PLACE).unwrap();
    let before = head_lefts(&scrolled);
    scrolled.menu.scroll_x.insert(place.clone(), 10);
    let after = head_lefts(&scrolled);
    for (was, now) in before.iter().zip(&after) {
        assert_eq!(was - now, 10, "every head moved by the offset");
    }
    scrolled.menu.scroll_x.insert(place, 100_000);
    let composed = compose(&scrolled.input()).unwrap();
    let table = find(&composed.scene().root, "table").expect("the table node");
    let most = number(table, "width-total") - number(table, "width-visible");
    assert_eq!(
        number(table, "scroll-x"),
        most,
        "the offset stops at the end"
    );
}

#[test]
fn the_rows_that_do_not_fit_scroll_like_a_list() {
    // the height of the table area depends on the chrome of the page: find a window height that shows some rows but not all
    let mut short = case();
    let place = ElementId::parse(PLACE).unwrap();
    let height = (100..400)
        .step_by(8)
        .find(|height| {
            short.size = compose_support::size(400, *height);
            let composed = compose(&short.input()).unwrap();
            let table = find(&composed.scene().root, "table").expect("the table node");
            (1..3).contains(&list_of(table, "rows").len())
        })
        .expect("a height that shows some rows");
    short.size = compose_support::size(400, height);
    let composed = compose(&short.input()).unwrap();
    let table = find(&composed.scene().root, "table").expect("the table node");
    assert_eq!(number(table, "count"), 3);
    assert_eq!(number(table, "offset"), 0);
    short.menu.scroll.insert(place, 1);
    let composed = compose(&short.input()).unwrap();
    let table = find(&composed.scene().root, "table").expect("the table node");
    assert_eq!(number(table, "offset"), 1);
    let first = label(&list_of(&list_of(table, "rows")[0], "cells")[0]);
    assert_eq!(
        first, "Call Ben",
        "the first row shown is the second record"
    );
}

#[test]
fn the_least_column_width_is_a_setting() {
    let mut wide = named_or_plain();
    wide.settings =
        fs_core_compositor::compose::ComposeSettings::standard().with_min_column_width(150);
    let composed = compose(&wide.input()).unwrap();
    let table = find(&composed.scene().root, "table").expect("the table node");
    for head in list_of(table, "columns") {
        assert!(
            head.geometry.width() >= 150,
            "a head is {} wide",
            head.geometry.width()
        );
    }
    assert!(
        slot_of(table, "width-total").is_some(),
        "3 x 150 pass the table"
    );
}

#[test]
fn a_dragged_head_gives_the_engine_the_column_the_pointer_and_the_drop_place() {
    let mut case = named_or_plain();
    let place = ElementId::parse(PLACE).unwrap();
    let composed = compose(&case.input()).unwrap();
    let table = find(&composed.scene().root, "table").expect("the table node");
    assert!(slot_of(table, "drag-column").is_none(), "no drag, no slots");
    case.menu.head = Some(fs_core_compositor::compose::HeadGesture::Reorder {
        place,
        field: "title".to_owned(),
        at: fs_core_engine::Point { x: 390, y: 50 },
        grab: 0,
    });
    let composed = compose(&case.input()).unwrap();
    let table = find(&composed.scene().root, "table").expect("the table node");
    assert_eq!(
        number(table, "drag-column"),
        0,
        "the first column is dragged"
    );
    assert_eq!(
        number(table, "drop-index"),
        2,
        "right of the middle of both others: last"
    );
    let left = i64::from(list_of(table, "columns")[0].geometry.x());
    assert_eq!(number(table, "drag-x"), 390 - left);
}

fn named_or_plain() -> Case {
    table_support::named_case()
}

#[test]
fn a_dragged_border_gives_the_engine_the_column_and_its_width_now() {
    let mut case = named_or_plain();
    case.menu.head = Some(fs_core_compositor::compose::HeadGesture::Resize {
        place: ElementId::parse(PLACE).unwrap(),
        field: "due".to_owned(),
        left: 0,
        right: 100,
        grab: 2,
    });
    let composed = compose(&case.input()).unwrap();
    let table = find(&composed.scene().root, "table").expect("the table node");
    assert_eq!(number(table, "resize-column"), 1, "the second column");
    let width = i64::from(list_of(table, "columns")[1].geometry.width());
    assert_eq!(number(table, "resize-width"), width, "the width it has now");
    assert!(slot_of(table, "drag-column").is_none(), "no column drag");
}

/// The widths of the heads of the table when the person's layout is `layout`.
fn head_widths(layout: &str) -> (Vec<u32>, fs_core_compositor::compose::Composed) {
    let mut case = named_or_plain();
    let key =
        fs_object_grid_layout::GridKey::parse("net.freesynergy.Tasks/table-record/tasks").unwrap();
    case.settings =
        fs_core_compositor::compose::ComposeSettings::standard().with_grid_layout(&key, layout);
    let composed = compose(&case.input()).unwrap();
    let table = find(&composed.scene().root, "table").expect("the table node");
    let widths = list_of(table, "columns")
        .iter()
        .map(|head| head.geometry.width())
        .collect();
    (widths, composed)
}

#[test]
fn a_resize_never_changes_the_other_columns_with_two_or_three_columns() {
    let place = ElementId::parse(PLACE).unwrap();
    // two columns (the third hidden), then all three: the layout of the person names no width at all (shares)
    for (layout, columns) in [
        ("title\ndue\nprogress hidden\n", 2),
        ("title\ndue\nprogress\n", 3),
    ] {
        let (before, composed) = head_widths(layout);
        assert_eq!(before.len(), columns);
        let change = composed
            .resized_layout(&place, "title", 150)
            .expect("a layout");
        let (after, _) = head_widths(&change.layout.to_text());
        assert_eq!(
            after[0], 150,
            "the border follows the pointer ({columns} columns)"
        );
        assert_eq!(
            &after[1..],
            &before[1..],
            "no other column changed ({columns} columns)"
        );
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
