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
fn best_fit_makes_a_column_as_wide_as_its_longest_text() {
    let composed = compose(&case_named().input()).unwrap();
    let key =
        fs_object_grid_layout::GridKey::parse("net.freesynergy.Tasks/table-record/tasks").unwrap();
    let places = composed.places_of(&key);
    let change = composed
        .best_fit_layout(&places[0], "title", 10, 8)
        .expect("a layout");
    // "Water plants" is the longest text of the column: 12 characters of 10 px and 8 px on each side
    assert!(
        change.layout.to_text().contains("width=136"),
        "{}",
        change.layout.to_text()
    );
    assert!(
        composed
            .best_fit_layout(&places[0], "nothing", 10, 8)
            .is_none()
    );
}

fn case_named() -> Case {
    let mut case = case();
    let described = table_support::DESCRIPTION.replace(
        "block = \"table\"\nsource = 1\n",
        "block = \"table\"\nsource = 1\nset = { grid = \"tasks\" }\n",
    );
    let known =
        fs_core_compositor::description::KnownBlocks::from_names(table_support::BLOCKS).unwrap();
    case.description = fs_core_compositor::description::read_description(
        &described,
        &known,
        fs_core_compositor::description::ReadLimits::default(),
    )
    .unwrap();
    case
}
