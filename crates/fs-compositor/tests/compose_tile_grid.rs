//! A `tile-grid` block lays the records of its source as tiles of the tile size, left to right then down, with the slots `title`, `face`
//! (a picture) and one list slot `facts`; the selected record's tile is `Selected`; a `list` block over the same source is unchanged.
//!
//! Pattern: Example-based rows over the pure function `compose`.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;

use std::fmt::Write;

use compose_support::Case;
use fs_compositor::compose::{BlockSupport, compose};
use fs_compositor::description::{KnownBlocks, ReadLimits, read_description};
use fs_core_engine_contract::{
    BlockName, EngineCapabilities, FrameFormat, MaxSize, Node, NodeState, SlotName, SlotValue,
    StateFlag,
};

const BLOCKS: [&str; 6] = ["app-window", "list", "tile-grid", "tile", "item", "text"];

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
id = "tile-record"
extends = "net.freesynergy.Tasks"
title = "tile-title"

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
block = "tile-grid"
source = 1
"#,
    );
    let binds = [
        ("title", 0, "title"),
        ("face", 0, "image"),
        ("facts", 1, "size"),
        ("facts", 0, "taken"),
    ];
    for (number, (slot, nth, field)) in binds.iter().enumerate() {
        text.push_str(&bind(
            "grid",
            u32::try_from(number).unwrap(),
            slot,
            *nth,
            field,
        ));
    }
    text.push_str(
        "\n[[page.place]]\nelem = \"block:list\"\nat = \"list\"\nblock = \"list\"\nsource = 1\n",
    );
    text.push_str(&bind("list", 0, "label", 0, "title"));
    text
}

fn records(count: u32) -> String {
    let mut text = String::new();
    for n in 1..=count {
        write!(
            text,
            "\n[[record]]\nid = \"urn:uuid:0190a000-0000-7000-8000-00000000a00{n}\"\ntitle = \"Shot {n}\"\nimage = {{ picture = \"shot-{n}\" }}\nsize = {n}\ntaken = \"May\"\n"
        )
        .unwrap();
    }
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
    case.forms = compose_support::forms(&records(5));
    case.size = compose_support::size(400, 800);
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

#[test]
fn tiles_fill_the_area_left_to_right_then_down() {
    let composed = compose(&case().input()).unwrap();
    let grid = find(&composed.scene().root, "tile-grid").expect("the grid node");
    assert!(!grid.children.is_empty(), "no tiles");
    let places: Vec<(i32, i32, u32, u32)> = grid
        .children
        .iter()
        .map(|tile| {
            let g = tile.geometry;
            (g.x(), g.y(), g.width(), g.height())
        })
        .collect();
    assert_eq!(places[0], (grid.geometry.x(), grid.geometry.y(), 160, 160));
    assert_eq!(places[1].0, grid.geometry.x() + 160);
    assert_eq!(places[1].1, grid.geometry.y());
    assert_eq!(places[2].0, grid.geometry.x());
    assert_eq!(places[2].1, grid.geometry.y() + 160);
    assert!(
        grid.children
            .iter()
            .all(|tile| tile.block.as_str() == "tile")
    );
}

#[test]
fn a_tile_has_title_face_and_facts() {
    let composed = compose(&case().input()).unwrap();
    let grid = find(&composed.scene().root, "tile-grid").unwrap();
    let tile = &grid.children[0];
    let Some(SlotValue::Text(heading)) = slot_of(tile, "title") else {
        panic!("no title: {:?}", tile.slots);
    };
    assert_eq!(heading.as_str(), "Shot 1");
    let Some(SlotValue::Picture(face)) = slot_of(tile, "face") else {
        panic!("no face: {:?}", tile.slots);
    };
    assert_eq!(face.as_str(), "shot-1");
    let Some(SlotValue::List(facts)) = slot_of(tile, "facts") else {
        panic!("no facts: {:?}", tile.slots);
    };
    let labels: Vec<&str> = facts
        .iter()
        .map(|fact| match slot_of(fact, "label") {
            Some(SlotValue::Text(text)) => text.as_str(),
            other => panic!("label: {other:?}"),
        })
        .collect();
    assert_eq!(labels, ["taken", "size"]);
}

#[test]
fn a_bad_picture_name_leaves_the_slot_unset() {
    let mut case = case();
    case.forms = compose_support::forms(
        "\n[[record]]\nid = \"urn:uuid:0190a000-0000-7000-8000-00000000a001\"\ntitle = \"Shot\"\nimage = { picture = \"Not Valid!\" }\n",
    );
    let composed = compose(&case.input()).unwrap();
    let grid = find(&composed.scene().root, "tile-grid").unwrap();
    assert!(slot_of(&grid.children[0], "face").is_none());
}

#[test]
fn the_selected_record_has_the_selected_tile() {
    let mut case = case();
    case.menu.selection = Some(
        fs_core_value::Reference::parse("urn:uuid:0190a000-0000-7000-8000-00000000a002").unwrap(),
    );
    let composed = compose(&case.input()).unwrap();
    let grid = find(&composed.scene().root, "tile-grid").unwrap();
    let selected = NodeState::default().with(StateFlag::Selected);
    assert_eq!(grid.children[1].state, selected);
    assert_ne!(grid.children[0].state, selected);
}

#[test]
fn a_list_block_over_the_same_source_is_unchanged() {
    let composed = compose(&case().input()).unwrap();
    let list = find(&composed.scene().root, "list").expect("the list node");
    assert!(
        list.children
            .iter()
            .all(|item| item.block.as_str() == "item")
    );
    assert!(slot_of(&list.children[0], "face").is_none());
}

#[test]
fn an_area_lower_than_one_tile_shows_one_clipped_row() {
    let mut case = case();
    let full = description();
    let cut = full
        .find("\n[[page.place]]\nelem = \"block:list\"")
        .unwrap();
    let known = KnownBlocks::from_names(BLOCKS).unwrap();
    case.description = read_description(&full[..cut], &known, ReadLimits::default()).unwrap();
    case.size = compose_support::size(400, 124);
    let composed = compose(&case.input()).unwrap();
    let grid = find(&composed.scene().root, "tile-grid").expect("the grid node");
    let area_height = grid.geometry.height();
    assert!(area_height < 160, "the area is {area_height} high");
    assert!(!grid.children.is_empty(), "no tiles");
    assert!(
        grid.children
            .iter()
            .all(|tile| tile.geometry.height() == area_height),
        "a tile is not clipped to the area"
    );
}
