//! Rows for the frame `split`: the settings `axis` (`row` or `column`) and `sizes` (shares relative to their sum, the last part takes
//! the remainder); bad words and a wrong count are refused.
//!
//! Pattern: Example-based rows over the pure function `compose`.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;

use std::fmt::Write;

use compose_support::Case;
use fs_compositor::compose::{BlockSupport, ComposeCode, compose};
use fs_compositor::description::{KnownBlocks, ReadLimits, read_description};
use fs_core_engine_contract::{BlockName, EngineCapabilities, FrameFormat, MaxSize, Node, Scene};

const BLOCKS: [&str; 4] = ["app-window", "split", "text", "list"];

/// A page with one split frame of `count` list parts and the frame settings `set`.
fn page(count: usize, set: &str) -> String {
    let mut text = format!(
        r#"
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
{set}
"#
    );
    for index in 0..count {
        write!(
            text,
            "\n[[page.place.place]]\nelem = \"block:part{index}\"\nat = \"part{index}\"\nblock = \"list\"\n"
        )
        .unwrap();
    }
    text
}

fn case(count: usize, set: &str, width: u32, height: u32) -> Case {
    let mut case = Case::tasks();
    let known = KnownBlocks::from_names(BLOCKS).unwrap();
    case.description = read_description(&page(count, set), &known, ReadLimits::default()).unwrap();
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

/// The boxes (x, y, width, height) of every node of the block.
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

fn composed(count: usize, set: &str, width: u32, height: u32) -> Vec<(i32, i32, u32, u32)> {
    let case = case(count, set, width, height);
    let result = compose(&case.input()).unwrap();
    boxes(result.scene(), "list")
}

fn refused(count: usize, set: &str) -> ComposeCode {
    let case = case(count, set, 1000, 400);
    compose(&case.input()).unwrap_err().code()
}

#[test]
fn sizes_share_the_width_relative_to_their_sum() {
    let parts = composed(3, "set = { sizes = \"40 34 26\" }", 1000, 400);
    let widths: Vec<u32> = parts.iter().map(|p| p.2).collect();
    assert_eq!(widths, vec![400, 340, 260], "{parts:?}");
    assert_eq!(parts[1].0, parts[0].0 + 400);
    assert_eq!(parts[2].0, parts[1].0 + 340);
}

#[test]
fn the_last_part_takes_the_remainder_of_the_division() {
    let parts = composed(2, "set = { sizes = \"1 2\" }", 1000, 400);
    assert_eq!(parts[0].2, 333, "{parts:?}");
    assert_eq!(parts[1].2, 667, "{parts:?}");
}

#[test]
fn the_column_axis_stacks_the_parts_by_sizes() {
    let parts = composed(
        2,
        "set = { axis = \"column\", sizes = \"30 70\" }",
        1000,
        400,
    );
    let total = parts[0].3 + parts[1].3;
    assert_eq!(parts[0].3, total * 30 / 100, "{parts:?}");
    assert_eq!(parts[1].3, total - parts[0].3, "{parts:?}");
    assert_eq!(parts[0].0, parts[1].0, "same left edge: {parts:?}");
    assert_eq!(
        parts[1].1,
        parts[0].1 + i32::try_from(parts[0].3).unwrap(),
        "{parts:?}"
    );
}

#[test]
fn without_settings_the_shares_are_equal_side_by_side() {
    let parts = composed(2, "", 1000, 400);
    assert_eq!(parts[0].2, 500, "{parts:?}");
    assert_eq!(parts[1].2, 500, "{parts:?}");
    assert_eq!(parts[0].1, parts[1].1, "{parts:?}");
}

#[test]
fn a_count_that_differs_from_the_parts_is_refused() {
    assert_eq!(
        refused(3, "set = { sizes = \"50 50\" }"),
        ComposeCode::TextBad
    );
}

#[test]
fn a_zero_or_a_non_number_size_is_refused() {
    assert_eq!(
        refused(2, "set = { sizes = \"50 0\" }"),
        ComposeCode::TextBad
    );
    assert_eq!(
        refused(2, "set = { sizes = \"50 wide\" }"),
        ComposeCode::TextBad
    );
}

#[test]
fn a_bad_axis_word_is_refused() {
    assert_eq!(
        refused(2, "set = { axis = \"rows\" }"),
        ComposeCode::TextBad
    );
}
