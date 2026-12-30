//! The places `empty` and `partial` of a `list-detail` page: `empty` shows INSTEAD of `side` and `main` when every source of the page has
//! no record and is not composed otherwise; `partial` shows as a strip below them only when a page says `partial = true`.
//!
//! Pattern: Example-based rows over the pure function `compose`.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;

use compose_support::Case;
use fs_core_compositor::compose::{BlockSupport, compose};
use fs_core_compositor::description::{KnownBlocks, ReadLimits, read_description};
use fs_core_engine::{BlockName, EngineCapabilities, FrameFormat, MaxSize, Node, Scene};

const BLOCKS: [&str; 6] = [
    "app-window",
    "list",
    "item",
    "text",
    "empty-state",
    "partial-notice",
];

const ONE_RECORD: &str = r#"
[[record]]
id = "urn:uuid:0190a000-0000-7000-8000-00000000a001"
title = "Buy bread"
"#;

const DESCRIPTION: &str = r#"
schema = 4
kind = "frontend"
id = "empty-window"
extends = "net.freesynergy.Tasks"
title = "empty-title"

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
navigation = "list-detail"

[[page.place]]
elem = "block:side"
at = "side"
block = "list"
source = 1

[[page.place]]
elem = "block:main"
at = "main"
block = "text"

[[page.place]]
elem = "block:empty"
at = "empty"
block = "empty-state"

[[page.place]]
elem = "block:partial"
at = "partial"
block = "partial-notice"
"#;

fn case(records: &str) -> Case {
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
    case.forms = compose_support::forms(records);
    case.size = compose_support::size(800, 400);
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

fn count(scene: &Scene, block: &str) -> usize {
    let mut found = Vec::new();
    collect(&scene.root, block, &mut found);
    found.len()
}

fn width_of(scene: &Scene, block: &str) -> u32 {
    let mut found = Vec::new();
    collect(&scene.root, block, &mut found);
    found.first().expect("the block is there").geometry.width()
}

#[test]
fn a_page_without_records_shows_the_empty_place_instead_of_side_and_main() {
    let composed = compose(&case("").input()).unwrap();
    let scene = composed.scene();
    assert_eq!(count(scene, "empty-state"), 1);
    assert_eq!(count(scene, "list"), 0, "the side is not composed");
    assert_eq!(count(scene, "text"), 0, "the main is not composed");
    assert_eq!(
        width_of(scene, "empty-state"),
        800,
        "it takes the whole area"
    );
    assert!(composed.notes().is_empty(), "{:?}", composed.notes());
}

#[test]
fn a_page_with_a_record_hides_the_empty_place() {
    let composed = compose(&case(ONE_RECORD).input()).unwrap();
    let scene = composed.scene();
    assert_eq!(count(scene, "empty-state"), 0);
    assert_eq!(count(scene, "list"), 1);
    assert_eq!(count(scene, "text"), 1);
    assert!(composed.notes().is_empty(), "{:?}", composed.notes());
}

#[test]
fn the_partial_place_shows_only_when_the_page_says_partial() {
    let plain = compose(&case(ONE_RECORD).input()).unwrap();
    assert_eq!(count(plain.scene(), "partial-notice"), 0);
    let marked = format!("partial = true\n{ONE_RECORD}");
    let composed = compose(&case(&marked).input()).unwrap();
    let scene = composed.scene();
    assert_eq!(count(scene, "partial-notice"), 1);
    assert_eq!(count(scene, "list"), 1, "the side is still there");
    let mut strip = Vec::new();
    collect(&scene.root, "partial-notice", &mut strip);
    let mut list = Vec::new();
    collect(&scene.root, "list", &mut list);
    assert!(
        strip[0].geometry.y()
            >= list[0].geometry.y() + i32::try_from(list[0].geometry.height()).unwrap(),
        "the strip stands below the list"
    );
}

#[test]
fn a_partial_flag_that_is_not_a_flag_is_refused() {
    let bad = format!("partial = \"yes\"\n{ONE_RECORD}");
    assert!(compose(&case(&bad).input()).is_err(), "a text is no flag");
}

#[test]
fn an_empty_and_partial_page_shows_only_the_empty_place() {
    let composed = compose(&case("partial = true\n").input()).unwrap();
    let scene = composed.scene();
    assert_eq!(count(scene, "empty-state"), 1);
    assert_eq!(count(scene, "partial-notice"), 0);
}
