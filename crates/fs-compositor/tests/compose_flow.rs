//! Rows for the frame `flow` and the height of the main area: parts in lines that shrink before they wrap, a `fill` part between one-line
//! parts, and a side-by-side frame of one-line parts that is one line high (no gap above the status line).
//!
//! Pattern: Example-based rows over the pure function `compose`.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;

use std::fmt::Write;

use compose_support::Case;
use fs_compositor::compose::{BlockSupport, ComposeCode, NoteCode, compose};
use fs_compositor::description::{ElementId, KnownBlocks, ReadLimits, read_description};
use fs_core_engine_contract::{BlockName, EngineCapabilities, FrameFormat, MaxSize, Node, Scene};

const BLOCKS: [&str; 6] = ["app-window", "flow", "split", "text", "list", "status-line"];

/// A page whose places are `body` (rows of TOML places).
fn page(body: &str) -> String {
    format!(
        r#"
schema = 4
kind = "frontend"
id = "flow-window"
extends = "net.freesynergy.Tasks"
title = "flow-title"

[[page]]
elem = "page:main"
page = "main"
frame = "app-window"
navigation = "single"
{body}
"#
    )
}

fn place(name: &str, block: &str) -> String {
    format!("\n[[page.place]]\nelem = \"block:{name}\"\nat = \"{name}\"\nblock = \"{block}\"\n")
}

fn flow_of(count: usize, set: &str) -> String {
    let mut text = format!(
        "\n[[page.place]]\nelem = \"frame:flow\"\nat = \"flow\"\nframe = \"flow\"\nset = {{ {set} }}\n"
    );
    for index in 0..count {
        write!(
            text,
            "\n[[page.place.place]]\nelem = \"block:part{index}\"\nat = \"part{index}\"\nblock = \"text\"\n"
        )
        .unwrap();
    }
    text
}

fn case(body: &str, width: u32, height: u32) -> Case {
    let mut case = Case::tasks();
    let known = KnownBlocks::from_names(BLOCKS).unwrap();
    case.description = read_description(&page(body), &known, ReadLimits::default()).unwrap();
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
fn parts_that_fit_by_their_smallest_width_share_one_line() {
    let case = case(&flow_of(3, "gap = \"0\""), 300, 200);
    let composed = compose(&case.input()).unwrap();
    let parts = boxes(composed.scene(), "text");
    assert_eq!(parts.len(), 3);
    assert!(
        parts.iter().all(|p| p.1 == parts[0].1),
        "one line: {parts:?}"
    );
    assert!(
        parts.iter().all(|p| p.2 < 192),
        "shrunk below the wish: {parts:?}"
    );
    assert_eq!(parts[1].0, parts[0].0 + i32::try_from(parts[0].2).unwrap());
}

#[test]
fn parts_wrap_only_when_the_smallest_widths_do_not_fit() {
    let case = case(&flow_of(3, "justify = \"start\""), 250, 200);
    let composed = compose(&case.input()).unwrap();
    let parts = boxes(composed.scene(), "text");
    assert_eq!(parts[0].1, parts[1].1);
    assert!(parts[2].1 > parts[1].1, "the third part wraps: {parts:?}");
    assert_eq!(
        parts[2].0, parts[0].0,
        "justify start: the second line starts at the left"
    );
}

#[test]
fn a_bad_justify_word_is_refused() {
    let case = case(&flow_of(2, "justify = \"middle\""), 300, 200);
    let refusal = compose(&case.input()).unwrap_err();
    assert_eq!(refusal.code(), ComposeCode::TextBad);
}

#[test]
fn the_part_that_fills_takes_the_height_between_the_one_line_parts() {
    let body = [
        place("top", "text"),
        place("main", "list"),
        place("bottom", "status-line"),
    ]
    .concat();
    let case = case(&body, 300, 200);
    let composed = compose(&case.input()).unwrap();
    let scene = composed.scene();
    let (top, list, bottom) = (
        boxes(scene, "text")[0],
        boxes(scene, "list")[0],
        boxes(scene, "status-line")[0],
    );
    assert_eq!(top.3, 24);
    assert_eq!(bottom.3, 24);
    assert_eq!(list.1, top.1 + 24, "{top:?} {list:?} {bottom:?}");
    assert_eq!(
        list.1 + i32::try_from(list.3).unwrap(),
        bottom.1,
        "no gap above the status line"
    );
}

#[test]
fn a_side_by_side_frame_of_one_line_parts_is_one_line_high() {
    let body = format!(
        "{}\n[[page.place]]\nelem = \"frame:bar\"\nat = \"bar\"\nframe = \"split\"\n{}{}",
        place("main", "list"),
        place("clock", "text").replace("[[page.place]]", "[[page.place.place]]"),
        place("status", "status-line").replace("[[page.place]]", "[[page.place.place]]"),
    );
    let case = case(&body, 300, 200);
    let composed = compose(&case.input()).unwrap();
    let scene = composed.scene();
    let (list, clock) = (boxes(scene, "list")[0], boxes(scene, "text")[0]);
    assert_eq!(clock.3, 24);
    assert_eq!(
        list.1 + i32::try_from(list.3).unwrap(),
        clock.1,
        "{list:?} {clock:?}"
    );
}

#[test]
fn a_part_with_a_maximum_below_the_minimum_is_clamped_and_noted() {
    let body = flow_of(1, "justify = \"start\"").replace(
        "block = \"text\"\n",
        "block = \"text\"\nset = { max-width = \"10\" }\n",
    );
    let case = case(&body, 300, 200);
    let composed = compose(&case.input()).unwrap();
    let notes = composed.notes();
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert_eq!(notes[0].code(), NoteCode::SizeClamped);
    assert_eq!(notes[0].setting(), Some("max-width"));
    assert_eq!(
        notes[0].element(),
        &ElementId::parse("block:part0").unwrap()
    );
}
