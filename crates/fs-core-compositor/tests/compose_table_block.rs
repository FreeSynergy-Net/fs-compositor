//! A table block (`table`) shows its records as the slots `columns` (one node per `cells` bind, labelled by field name) and `rows` (one
//! node per record with the list slot `cells` of displayed values); a `list` block over the same source keeps its item children.
//!
//! Pattern: Example-based rows over the pure function `compose`.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;
mod table_support;

use fs_core_compositor::compose::{NoteCode, compose};
use fs_core_engine::{NodeState, SlotValue, StateFlag};
use table_support::{RECORDS, case, find, label, list_of, slot_of};

#[test]
fn a_table_shows_columns_and_rows() {
    let composed = compose(&case().input()).unwrap();
    let table = find(&composed.scene().root, "table").expect("the table node");
    assert!(table.children.is_empty(), "{:?}", table.children);
    assert!(slot_of(table, "count").is_none(), "no paging slot");
    assert!(slot_of(table, "offset").is_none(), "no paging slot");
    let columns: Vec<String> = list_of(table, "columns").iter().map(label).collect();
    assert_eq!(columns, ["title", "due", "progress"]);
    let rows = list_of(table, "rows");
    assert_eq!(rows.len(), 3);
    let shown: Vec<Vec<String>> = rows
        .iter()
        .map(|row| list_of(row, "cells").iter().map(label).collect())
        .collect();
    assert_eq!(shown[0], ["Buy bread", "monday", "40"]);
    assert_eq!(shown[1], ["Call Ben", "friday", "100"]);
    assert_eq!(shown[2], ["Water plants", "", "0"]);
}

#[test]
fn a_table_has_the_caption_of_its_title() {
    let composed = compose(&case().input()).unwrap();
    let table = find(&composed.scene().root, "table").expect("the table node");
    let Some(SlotValue::Text(caption)) = slot_of(table, "caption") else {
        panic!("no caption: {:?}", table.slots);
    };
    assert_eq!(caption.as_str(), "Tasks");
}

#[test]
fn a_list_block_over_the_same_source_is_unchanged() {
    let composed = compose(&case().input()).unwrap();
    let list = find(&composed.scene().root, "list").expect("the list node");
    assert_eq!(list.children.len(), 3);
    assert!(slot_of(list, "rows").is_none(), "no rows slot on a list");
}

#[test]
fn the_row_of_the_selected_record_carries_the_selected_state() {
    let mut case = case();
    case.menu.selection = Some(
        fs_core_value::Reference::parse("urn:uuid:0190a000-0000-7000-8000-00000000a002").unwrap(),
    );
    let composed = compose(&case.input()).unwrap();
    let table = find(&composed.scene().root, "table").expect("the table node");
    let rows = list_of(table, "rows");
    let selected = NodeState::default().with(StateFlag::Selected);
    assert_eq!(rows[1].state, selected, "the second row is selected");
    assert_ne!(rows[0].state, selected, "the first row is not");
    assert_ne!(rows[2].state, selected, "the third row is not");
}

#[test]
fn every_row_has_its_own_place_below_the_header_row() {
    let composed = compose(&case().input()).unwrap();
    let table = find(&composed.scene().root, "table").expect("the table node");
    let rows = list_of(table, "rows");
    let tops: Vec<i32> = rows.iter().map(|row| row.geometry.y()).collect();
    assert_eq!(tops[1] - tops[0], 32, "one item height apart: {tops:?}");
    assert_eq!(tops[2] - tops[1], 32, "one item height apart: {tops:?}");
    assert_eq!(
        tops[0] - table.geometry.y(),
        32,
        "below the header row: {tops:?}"
    );
    assert!(
        rows.iter().all(|row| row.geometry.height() == 32),
        "each row is one item high"
    );
}

#[test]
fn a_column_shows_the_text_of_its_label_key_and_falls_back_with_a_note() {
    let mut case = case();
    let labelled =
        format!("[label]\ntitle = \"table-title\"\nprogress = \"no-such-key\"\n{RECORDS}");
    case.forms = compose_support::forms(&labelled);
    let composed = compose(&case.input()).unwrap();
    let table = find(&composed.scene().root, "table").expect("the table node");
    let columns: Vec<String> = list_of(table, "columns").iter().map(label).collect();
    // `title` has the text of its key, `due` has no key and `progress` names a key without a text: both show the field name
    assert_eq!(columns, ["Tasks", "due", "progress"]);
    let missing: Vec<_> = composed
        .notes()
        .iter()
        .filter(|note| note.code() == NoteCode::TextMissing)
        .collect();
    assert_eq!(missing.len(), 1, "one note for the place: {missing:?}");
    assert_eq!(missing[0].code().as_str(), "text-missing");
}

#[test]
fn a_label_table_that_is_not_a_table_of_texts_is_refused() {
    let mut case = case();
    case.forms = compose_support::forms(&format!("label = 3\n{RECORDS}"));
    assert!(
        compose(&case.input()).is_err(),
        "a number is no label table"
    );
    case.forms = compose_support::forms(&format!("[label]\ntitle = 3\n{RECORDS}"));
    assert!(compose(&case.input()).is_err(), "a label key is a text");
}
