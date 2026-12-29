//! A record-list block (`checklist`) puts its records into one list slot `items` (one item per record with its bound slots, the flag
//! `disabled` and the text `reason`); a `list` block over the same source keeps its item children.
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

const BLOCKS: [&str; 5] = ["app-window", "list", "checklist", "item", "text"];

const RECORDS: &str = r#"
[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-00000000a001"
title = "Buy bread"
done = false

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-00000000a002"
title = "Call Ben"
done = true

[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-00000000a003"
title = "Water plants"
done = false
"#;

const TICK: &str = r#"
[[page.place.bind]]
elem = "bind:check/3"
slot = "tick"
nth = 0
command = "tasks.done"
"#;

const DESCRIPTION: &str = r#"
schema = 4
kind = "frontend"
id = "checklist-record"
extends = "net.freesynergy.Tasks"
title = "checklist-title"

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
elem = "block:check"
at = "check"
block = "checklist"
source = 1
text = "not-yet"

[[page.place.bind]]
elem = "bind:check/1"
slot = "label"
nth = 0
field = "title"
role = "display"

[[page.place.bind]]
elem = "bind:check/2"
slot = "done"
nth = 0
field = "done"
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
elem = "message:not-yet"
key = "not-yet"
lang = "en"
text = "Not available yet"
"#;

fn case() -> Case {
    case_from(DESCRIPTION)
}

/// The description with the tick command bound to the checklist (the bind follows the binds of the checklist place).
fn ticking_case() -> Case {
    let at = DESCRIPTION
        .find("\n[[page.place]]\nelem = \"block:list\"")
        .unwrap();
    let mut text = String::from(&DESCRIPTION[..at]);
    text.push_str(TICK);
    text.push_str(&DESCRIPTION[at..]);
    case_from(&text)
}

fn case_from(text: &str) -> Case {
    let mut case = Case::tasks();
    let known = KnownBlocks::from_names(BLOCKS).unwrap();
    case.description = read_description(text, &known, ReadLimits::default()).unwrap();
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

fn shown(node: &Node, name: &str) -> String {
    match slot_of(node, name) {
        Some(SlotValue::Text(text)) => text.as_str().to_owned(),
        other => panic!("slot {name}: {other:?}"),
    }
}

#[test]
fn a_checklist_lists_its_records_in_one_slot() {
    let composed = compose(&case().input()).unwrap();
    let check = find(&composed.scene().root, "checklist").expect("the checklist node");
    assert!(check.children.is_empty(), "{:?}", check.children);
    assert!(slot_of(check, "count").is_none());
    assert!(slot_of(check, "offset").is_none());
    let Some(SlotValue::List(items)) = slot_of(check, "items") else {
        panic!("no items list: {:?}", check.slots);
    };
    assert_eq!(items.len(), 3);
    let labels: Vec<String> = items.iter().map(|item| shown(item, "label")).collect();
    assert_eq!(labels, ["Buy bread", "Call Ben", "Water plants"]);
    for item in items {
        assert_eq!(slot_of(item, "disabled"), Some(&SlotValue::Flag(true)));
        assert_eq!(shown(item, "reason"), "Not available yet");
        assert!(slot_of(item, "done").is_some());
    }
    assert_eq!(slot_of(&items[1], "done"), Some(&SlotValue::Flag(true)));
}

#[test]
fn a_list_block_over_the_same_source_is_unchanged() {
    let composed = compose(&case().input()).unwrap();
    let list = find(&composed.scene().root, "list").expect("the list node");
    assert_eq!(list.children.len(), 3);
    assert!(slot_of(list, "items").is_none());
}

#[test]
fn a_checklist_with_a_command_bind_is_not_disabled() {
    let composed = compose(&ticking_case().input()).unwrap();
    let check = find(&composed.scene().root, "checklist").expect("the checklist node");
    let Some(SlotValue::List(items)) = slot_of(check, "items") else {
        panic!("no items list: {:?}", check.slots);
    };
    assert_eq!(items.len(), 3);
    for item in items {
        assert_eq!(slot_of(item, "disabled"), Some(&SlotValue::Flag(false)));
        assert!(slot_of(item, "reason").is_none(), "{:?}", item.slots);
    }
}

#[test]
fn a_lowered_item_limit_limits_the_checklist() {
    let mut case = case();
    case.settings = case.settings.with_max_items(2);
    let composed = compose(&case.input()).unwrap();
    let check = find(&composed.scene().root, "checklist").expect("the checklist node");
    let Some(SlotValue::List(items)) = slot_of(check, "items") else {
        panic!("no items list: {:?}", check.slots);
    };
    assert_eq!(items.len(), 2);
}
