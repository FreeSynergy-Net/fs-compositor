//! A single-record block (`detail-page`) shows the first record of its source on its own node: the slots `title`, `summary` and `state`
//! and one list slot `fields` with a row per bind in `nth` order; a `list` block over the same source stays a list of item children.
//!
//! Pattern: Example-based rows over the pure function `compose`.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;

use compose_support::Case;
use fs_compositor::compose::{BlockSupport, compose};
use fs_compositor::description::{KnownBlocks, ReadLimits, read_description};
use fs_core_engine_contract::{
    BlockName, EngineCapabilities, FrameFormat, MaxSize, Node, SlotName, SlotValue,
};

const BLOCKS: [&str; 5] = ["app-window", "list", "detail-page", "item", "text"];

const RECORD: &str = r#"
[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-00000000a001"
title = "Buy bread"
summary = "From the corner shop"
state = "open"
assignee = "Ben"
due = 12
done = false
"#;

fn bind(place: &str, number: u32, slot: &str, nth: u32, field: &str) -> String {
    format!(
        "\n[[page.place.bind]]\nelem = \"bind:{place}/{number}\"\nslot = \"{slot}\"\nnth = {nth}\nfield = \"{field}\"\nrole = \"display\"\n"
    )
}

fn description() -> String {
    let mut text = String::from(
        r#"
schema = 4
kind = "frontend"
id = "detail-record"
extends = "net.freesynergy.Tasks"
title = "detail-title"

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
elem = "block:detail"
at = "detail"
block = "detail-page"
source = 1
"#,
    );
    // The rows are written out of order on purpose: `nth` gives the order.
    let binds = [
        ("title", 0, "title"),
        ("summary", 0, "summary"),
        ("state", 0, "state"),
        ("fields", 2, "due"),
        ("fields", 0, "assignee"),
        ("fields", 3, "done"),
        ("fields", 1, "missing"),
    ];
    for (number, (slot, nth, field)) in binds.iter().enumerate() {
        text.push_str(&bind(
            "detail",
            u32::try_from(number).unwrap(),
            slot,
            *nth,
            field,
        ));
    }
    text.push_str(
        r#"
[[page.place]]
elem = "block:list"
at = "list"
block = "list"
source = 1
"#,
    );
    text.push_str(&bind("list", 0, "label", 0, "title"));
    text
}

fn case() -> Case {
    let mut case = Case::tasks();
    let known = KnownBlocks::from_names(BLOCKS).unwrap();
    case.description = read_description(&description(), &known, ReadLimits::default()).unwrap();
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
        looks: Vec::new(),
        profile: fs_core_engine_contract::EngineProfile::default(),
    });
    case.forms = compose_support::forms(RECORD);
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

fn shown(node: &Node, name: &str) -> String {
    match slot_of(node, name) {
        Some(SlotValue::Text(text)) => text.as_str().to_owned(),
        other => panic!("slot {name}: {other:?}"),
    }
}

#[test]
fn a_detail_page_shows_the_first_record_on_its_own_node() {
    let composed = compose(&case().input()).unwrap();
    let detail = find(&composed.scene().root, "detail-page").expect("the detail node");
    assert_eq!(shown(detail, "title"), "Buy bread");
    assert_eq!(shown(detail, "summary"), "From the corner shop");
    assert_eq!(shown(detail, "state"), "open");
    assert!(detail.children.is_empty(), "{:?}", detail.children);
    assert!(slot_of(detail, "count").is_none());
    assert!(slot_of(detail, "offset").is_none());
}

#[test]
fn the_fields_are_one_list_slot_in_nth_order() {
    let composed = compose(&case().input()).unwrap();
    let detail = find(&composed.scene().root, "detail-page").unwrap();
    let Some(SlotValue::List(items)) = slot_of(detail, "fields") else {
        panic!("no fields list: {:?}", detail.slots);
    };
    let rows: Vec<(String, String)> = items
        .iter()
        .map(|item| (shown(item, "label"), shown(item, "value")))
        .collect();
    let expected = [
        ("assignee", "Ben"),
        ("missing", ""),
        ("due", "12"),
        ("done", "false"),
    ];
    assert_eq!(rows.len(), expected.len(), "{rows:?}");
    for (row, (label, value)) in rows.iter().zip(expected) {
        assert_eq!((row.0.as_str(), row.1.as_str()), (label, value));
    }
    assert!(items.iter().all(|item| item.block.as_str() == "item"));
}

#[test]
fn a_list_block_over_the_same_source_keeps_its_items() {
    let composed = compose(&case().input()).unwrap();
    let list = find(&composed.scene().root, "list").expect("the list node");
    assert_eq!(list.children.len(), 1);
    assert_eq!(shown(&list.children[0], "label"), "Buy bread");
    assert!(slot_of(list, "fields").is_none());
}

#[test]
fn no_record_leaves_the_node_without_fields() {
    let mut case = case();
    case.forms = compose_support::forms("");
    let composed = compose(&case.input()).unwrap();
    let detail = find(&composed.scene().root, "detail-page").unwrap();
    assert!(slot_of(detail, "fields").is_none());
    assert!(detail.children.is_empty(), "{:?}", detail.children);
}

#[test]
fn a_detail_page_follows_the_selected_record() {
    let mut case = case();
    let second = "\n[[record]]\nid = \"urn:uuid:0190a000-0000-7000-8000-00000000a002\"\ntitle = \"Write the report\"\nsummary = \"Due on Friday\"\nstate = \"open\"\nassignee = \"Ana\"\ndue = 14\ndone = false\n";
    case.forms = compose_support::forms(&format!("{RECORD}{second}"));
    case.menu.selection = Some(
        fs_core_value::Reference::parse("urn:uuid:0190a000-0000-7000-8000-00000000a002").unwrap(),
    );
    let composed = compose(&case.input()).unwrap();
    let detail = find(&composed.scene().root, "detail-page").expect("the detail node");
    assert_eq!(shown(detail, "title"), "Write the report");
}
