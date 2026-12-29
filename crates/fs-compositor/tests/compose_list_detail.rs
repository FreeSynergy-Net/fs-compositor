//! A page with `navigation = "list-detail"`: the `side` place stands left at the side width, the `main` place takes the rest, both as
//! high as the page area; every other place is not composed and noted; other navigations are unchanged.
//!
//! Pattern: Example-based rows over the pure function `compose`.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;

use compose_support::Case;
use fs_compositor::compose::{BlockSupport, NoteCode, compose};
use fs_compositor::description::{ElementId, KnownBlocks, ReadLimits, read_description};
use fs_core_engine_contract::{
    BlockName, EngineCapabilities, FrameFormat, MaxSize, Node, Scene, SlotName, SlotValue,
};

const BLOCKS: [&str; 4] = ["app-window", "text", "list", "empty-state"];

fn description(navigation: &str) -> String {
    format!(
        r#"
schema = 4
kind = "frontend"
id = "detail-window"
extends = "net.freesynergy.Tasks"
title = "detail-title"

[[page]]
elem = "page:main"
page = "main"
frame = "app-window"
navigation = "{navigation}"

[[page.place]]
elem = "block:side"
at = "side"
block = "list"

[[page.place]]
elem = "block:main"
at = "main"
block = "text"

[[page.place]]
elem = "block:empty"
at = "empty"
block = "text"
"#
    )
}

fn case(navigation: &str, width: u32, height: u32) -> Case {
    let mut case = Case::tasks();
    let known = KnownBlocks::from_names(BLOCKS).unwrap();
    case.description =
        read_description(&description(navigation), &known, ReadLimits::default()).unwrap();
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
    case.forms = Vec::new();
    case.size = compose_support::size(width, height);
    case
}

fn collect<'a>(node: &'a Node, block: &str, out: &mut Vec<&'a Node>) {
    if node.block.as_str() == block {
        out.push(node);
    }
    for child in &node.children {
        collect(child, block, out);
    }
}

fn boxes(scene: &Scene, block: &str) -> Vec<(i32, i32, u32, u32)> {
    let mut found = Vec::new();
    collect(&scene.root, block, &mut found);
    found
        .iter()
        .map(|n| {
            let g = &n.geometry;
            (g.x(), g.y(), g.width(), g.height())
        })
        .collect()
}

#[test]
fn side_and_main_stand_side_by_side() {
    let case = case("list-detail", 800, 400);
    let composed = compose(&case.input()).unwrap();
    let scene = composed.scene();
    let (side, main) = (boxes(scene, "list")[0], boxes(scene, "text")[0]);
    assert_eq!((side.0, side.2), (0, 280), "{side:?}");
    assert_eq!((main.0, main.2), (280, 800 - 280), "{main:?}");
    assert_eq!(side.1, main.1, "same top: {side:?} {main:?}");
}

#[test]
fn another_place_is_not_composed_and_noted() {
    let case = case("list-detail", 800, 400);
    let composed = compose(&case.input()).unwrap();
    assert_eq!(boxes(composed.scene(), "text").len(), 1);
    let notes = composed.notes();
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert_eq!(notes[0].code(), NoteCode::PlaceNotShown);
    assert_eq!(notes[0].code().as_str(), "place-not-shown");
    assert_eq!(
        notes[0].element(),
        &ElementId::parse("block:empty").unwrap()
    );
}

#[test]
fn a_single_page_is_unchanged() {
    let case = case("single", 800, 400);
    let composed = compose(&case.input()).unwrap();
    let scene = composed.scene();
    let (side, main) = (boxes(scene, "list")[0], boxes(scene, "text"));
    assert_eq!((side.0, side.2), (0, 800), "stacked: {side:?}");
    assert_eq!(main.len(), 2, "every place is composed");
    assert!(composed.notes().is_empty(), "{:?}", composed.notes());
}

#[test]
fn a_narrow_window_gives_the_side_half_the_width() {
    let case = case("list-detail", 500, 400);
    let composed = compose(&case.input()).unwrap();
    let scene = composed.scene();
    let (side, main) = (boxes(scene, "list")[0], boxes(scene, "text")[0]);
    assert_eq!(side.2, 250, "{side:?}");
    assert_eq!((main.0, main.2), (250, 250), "{main:?}");
}

#[test]
fn the_frame_node_tells_the_width_of_the_side() {
    let case = case("list-detail", 800, 400);
    let composed = compose(&case.input()).unwrap();
    let wanted = SlotName::parse("side-width").unwrap();
    let width = composed
        .scene()
        .root
        .slots
        .iter()
        .find(|slot| slot.name == wanted)
        .and_then(|slot| match slot.value {
            SlotValue::Number(number) => Some(number),
            _ => None,
        });
    assert_eq!(width, Some(280));
}
