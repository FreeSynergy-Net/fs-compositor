//! A table block (`table`) shows its records as the slots `columns` (one node per `cells` bind, labelled by field name) and `rows` (one
//! node per record with the list slot `cells` of displayed values); a `list` block over the same source keeps its item children.
//!
//! Pattern: Example-based rows over the pure function `compose`.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;

use compose_support::Case;
use fs_compositor::compose::{BlockSupport, NoteCode, compose};
use fs_compositor::description::{KnownBlocks, ReadLimits, read_description};
use fs_core_engine::{
    BlockName, EngineCapabilities, FrameFormat, MaxSize, Node, NodeState, SlotName, SlotValue,
    StateFlag,
};

const BLOCKS: [&str; 5] = ["app-window", "list", "table", "item", "text"];

const RECORDS: &str = r#"
[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-00000000a001"
title = "Buy bread"
due = "monday"
progress = 40

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-00000000a002"
title = "Call Ben"
due = "friday"
progress = 100

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-00000000a003"
title = "Water plants"
progress = 0
"#;

const DESCRIPTION: &str = r#"
schema = 4
kind = "frontend"
id = "table-record"
extends = "net.freesynergy.Tasks"
title = "table-title"

[[source]]
elem = "source:1"
n = 1
contract = "tasks@>=0.0.1, <0.2.0"
type = "Task"
scope = "all"

[[page]]
elem = "page:main"
page = "main"
frame = "app-window"
navigation = "single"

[[page.place]]
elem = "block:grid"
at = "grid"
block = "table"
source = 1
title = "table-title"

[[page.place.bind]]
elem = "bind:grid/1"
slot = "cells"
nth = 0
field = "title"
role = "display"

[[page.place.bind]]
elem = "bind:grid/2"
slot = "cells"
nth = 1
field = "due"
role = "display"

[[page.place.bind]]
elem = "bind:grid/3"
slot = "cells"
nth = 2
field = "progress"
role = "display"

[[page.place]]
elem = "block:list"
at = "list"
block = "list"
source = 1

[[page.place.bind]]
elem = "bind:list/1"
slot = "label"
nth = 0
field = "title"
role = "display"

[[message]]
elem = "message:table-title"
key = "table-title"
lang = "en"
text = "Tasks"
"#;

fn case() -> Case {
    let mut case = Case::tasks();
    let known = KnownBlocks::from_names(BLOCKS).unwrap();
    case.description = read_description(DESCRIPTION, &known, ReadLimits::default()).unwrap();
    case.supported = BlockSupport::from_capabilities(&EngineCapabilities {
        blocks: BLOCKS
            .iter()
            .map(|b| BlockName::parse(b).unwrap())
            .collect(),
        max_size: MaxSize {
            width: 4096,
            height: 4096,
        },
        formats: vec![FrameFormat::Png],
    });
    case.forms = compose_support::forms(RECORDS);
    case.size = compose_support::size(400, 400);
    case
}

fn find<'a>(node: &'a Node, block: &str) -> Option<&'a Node> {
    if node.block.as_str() == block {
        return Some(node);
    }
    node.children.iter().find_map(|child| find(child, block))
}

fn slot_of<'a>(node: &'a Node, name: &str) -> Option<&'a SlotValue> {
    let name = SlotName::parse(name).unwrap();
    node.slots
        .iter()
        .find(|slot| slot.name == name)
        .map(|slot| &slot.value)
}

fn list_of<'a>(node: &'a Node, name: &str) -> &'a [Node] {
    match slot_of(node, name) {
        Some(SlotValue::List(items)) => items,
        other => panic!("slot {name}: {other:?}"),
    }
}

fn label(node: &Node) -> String {
    match slot_of(node, "label") {
        Some(SlotValue::Text(text)) => text.as_str().to_owned(),
        other => panic!("label: {other:?}"),
    }
}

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
