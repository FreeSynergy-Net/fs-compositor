//! The dividers between panes: a pointer near the line of a divider holds it, a drag moves it (the parts keep their least length, the sum of
//! the two parts around the divider stays), and the window-local state recomposes the window with the new lengths: the parts of a `split`
//! frame and the side of a `list-detail` page.
//!
//! Pattern: Example-based rows over the pure function `compose`.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;

use compose_support::Case;
use fs_core_compositor::compose::{BlockSupport, Resized, compose};
use fs_core_compositor::description::{ElementId, KnownBlocks, ReadLimits, read_description};
use fs_core_engine::{
    BlockName, EngineCapabilities, FrameFormat, MaxSize, Node, Point, SlotName, SlotValue,
};

const BLOCKS: [&str; 5] = ["app-window", "split", "text", "list", "empty-state"];

const SPLIT: &str = r#"
schema = 4
kind = "frontend"
id = "split-window"
extends = "net.freesynergy.Tasks"
title = "split-title"

[[page]]
elem = "page:main"
page = "main"
frame = "app-window"
navigation = "single"

[[page.place]]
elem = "frame:split"
at = "split"
frame = "split"
set = { sizes = "1 1" }

[[page.place.place]]
elem = "block:part0"
at = "part0"
block = "list"

[[page.place.place]]
elem = "block:part1"
at = "part1"
block = "list"
"#;

const DETAIL: &str = r#"
schema = 4
kind = "frontend"
id = "detail-window"
extends = "net.freesynergy.Tasks"
title = "detail-title"

[[page]]
elem = "page:main"
page = "main"
frame = "app-window"
navigation = "list-detail"

[[page.place]]
elem = "block:side"
at = "side"
block = "list"

[[page.place]]
elem = "block:main"
at = "main"
block = "text"
"#;

fn case(description: &str, width: u32) -> Case {
    let mut case = Case::tasks();
    let known = KnownBlocks::from_names(BLOCKS).unwrap();
    case.description = read_description(description, &known, ReadLimits::default()).unwrap();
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
    case.forms = Vec::new();
    case.size = compose_support::size(width, 400);
    case
}

fn lists(node: &Node, out: &mut Vec<(i32, u32)>) {
    if node.block.as_str() == "list" {
        out.push((node.geometry.x(), node.geometry.width()));
    }
    node.children.iter().for_each(|child| lists(child, out));
}

fn parts(case: &Case) -> Vec<(i32, u32)> {
    let composed = compose(&case.input()).unwrap();
    let mut found = Vec::new();
    lists(&composed.scene().root, &mut found);
    found
}

fn at(x: i32) -> Point {
    Point { x, y: 200 }
}

#[test]
fn a_pointer_near_the_line_of_a_divider_holds_it() {
    let case = case(SPLIT, 400);
    let composed = compose(&case.input()).unwrap();
    let line = parts(&case)[1].0;
    for x in [line - 4, line, line + 4] {
        assert_eq!(composed.divider_at(at(x)), Some(0), "x = {x}");
    }
    for x in [line - 5, line + 5, line + 100] {
        assert_eq!(composed.divider_at(at(x)), None, "x = {x}");
    }
    assert_eq!(
        composed.divider_at(Point { x: line, y: 10_000 }),
        None,
        "below the window"
    );
}

#[test]
fn a_drag_moves_the_boundary_and_the_sum_of_the_two_parts_stays() {
    let case = case(SPLIT, 400);
    let composed = compose(&case.input()).unwrap();
    let before = parts(&case);
    let line = before[1].0;
    let moved = composed.resized(0, at(line + 50)).expect("a change");
    let place = ElementId::parse("frame:split").unwrap();
    assert_eq!(
        moved,
        Resized::Split(place, vec![before[0].1 + 50, before[1].1 - 50])
    );
    assert_eq!(composed.resized(0, at(line)), None, "no change, no state");
}

#[test]
fn the_parts_keep_their_least_length() {
    let case = case(SPLIT, 400);
    let composed = compose(&case.input()).unwrap();
    let total: u32 = parts(&case).iter().map(|p| p.1).sum();
    let Some(Resized::Split(_, left)) = composed.resized(0, at(-500)) else {
        panic!("a change was expected");
    };
    assert_eq!(left, vec![96, total - 96], "the least of a part is 96");
    let Some(Resized::Split(_, right)) = composed.resized(0, at(5000)) else {
        panic!("a change was expected");
    };
    assert_eq!(right, vec![total - 96, 96]);
}

#[test]
fn the_moved_lengths_recompose_the_window() {
    let mut case = case(SPLIT, 400);
    let composed = compose(&case.input()).unwrap();
    let Some(Resized::Split(place, lengths)) = composed.resized(0, at(parts(&case)[1].0 + 50))
    else {
        panic!("a change was expected");
    };
    case.menu.split.insert(place, lengths.clone());
    let after = parts(&case);
    assert_eq!([after[0].1, after[1].1], [lengths[0], lengths[1]]);
    assert_eq!(after[1].0, after[0].0 + i32::try_from(after[0].1).unwrap());
}

#[test]
fn a_lengths_state_of_the_wrong_count_is_ignored() {
    let mut case = case(SPLIT, 400);
    let before = parts(&case);
    case.menu
        .split
        .insert(ElementId::parse("frame:split").unwrap(), vec![10, 20, 30]);
    assert_eq!(parts(&case), before);
}

#[test]
fn the_side_of_a_list_detail_page_has_a_divider_too() {
    let mut case = case(DETAIL, 800);
    let composed = compose(&case.input()).unwrap();
    assert_eq!(
        composed.divider_at(at(280)),
        Some(0),
        "the default side is 280"
    );
    assert_eq!(composed.resized(0, at(400)), Some(Resized::Side(400)));
    assert_eq!(
        composed.resized(0, at(5000)),
        Some(Resized::Side(400)),
        "never wider than half of the page"
    );
    assert_eq!(composed.resized(0, at(0)), Some(Resized::Side(96)));
    case.menu.side = Some(300);
    let wanted = SlotName::parse("side-width").unwrap();
    let recomposed = compose(&case.input()).unwrap();
    let told = recomposed
        .scene()
        .root
        .slots
        .iter()
        .find(|slot| slot.name == wanted)
        .map(|slot| slot.value.clone());
    assert_eq!(told, Some(SlotValue::Number(300)));
    assert_eq!(parts(&case)[0].1, 300, "the side is 300 wide");
}
