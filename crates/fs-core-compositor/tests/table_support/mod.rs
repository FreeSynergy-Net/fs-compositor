//! The shared table case of the compose tests: the description with a table and a list over the task records, and the readers of the nodes.
//!
//! Pattern: Test fixture builder.
//!
//! Written with AI help (Claude Sonnet 5.5).
#![allow(dead_code)] // each test file uses a part

use super::compose_support::{self, Case};
use fs_core_compositor::compose::BlockSupport;
use fs_core_compositor::description::{KnownBlocks, ReadLimits, read_description};
use fs_core_engine::{
    BlockName, EngineCapabilities, FrameFormat, MaxSize, Node, SlotName, SlotValue,
};

pub const BLOCKS: [&str; 5] = ["app-window", "list", "table", "item", "text"];

pub const RECORDS: &str = r#"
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

pub const DESCRIPTION: &str = r#"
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

pub fn case() -> Case {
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
        looks: Vec::new(),
        profile: fs_core_engine::EngineProfile::default(),
    });
    case.forms = compose_support::forms(RECORDS);
    case.size = compose_support::size(400, 400);
    case
}

/// The same case with the table naming its grid (`tasks`), so that its columns can be changed.
pub fn named_case() -> Case {
    let mut case = case();
    let described = DESCRIPTION.replace(
        "block = \"table\"\nsource = 1\n",
        "block = \"table\"\nsource = 1\nset = { grid = \"tasks\" }\n",
    );
    let known = KnownBlocks::from_names(BLOCKS).unwrap();
    case.description = read_description(&described, &known, ReadLimits::default()).unwrap();
    case
}

pub fn find<'a>(node: &'a Node, block: &str) -> Option<&'a Node> {
    if node.block.as_str() == block {
        return Some(node);
    }
    node.children.iter().find_map(|child| find(child, block))
}

pub fn slot_of<'a>(node: &'a Node, name: &str) -> Option<&'a SlotValue> {
    let name = SlotName::parse(name).unwrap();
    node.slots
        .iter()
        .find(|slot| slot.name == name)
        .map(|slot| &slot.value)
}

pub fn list_of<'a>(node: &'a Node, name: &str) -> &'a [Node] {
    match slot_of(node, name) {
        Some(SlotValue::List(items)) => items,
        other => panic!("slot {name}: {other:?}"),
    }
}

pub fn label(node: &Node) -> String {
    match slot_of(node, "label") {
        Some(SlotValue::Text(text)) => text.as_str().to_owned(),
        other => panic!("label: {other:?}"),
    }
}
