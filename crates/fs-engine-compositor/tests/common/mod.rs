//! Shared helpers of the description tests: the known block names and a small valid description to change one line of.
//!
//! Pattern: Test fixture builder.
//!
//! Written with AI help (Claude Sonnet 5.5).
#![allow(dead_code)] // each test file uses a part

use fs_engine_compositor::description::{
    Description, DescriptionCode, KnownBlocks, ReadLimits, read_description,
};

/// The 25 block names real descriptions use (inventory 2026-12-26 table 1a); `detail` is NOT in it.
pub const USED_BLOCKS: [&str; 25] = [
    "empty-state",
    "partial-notice",
    "form-field",
    "grid",
    "select",
    "board",
    "calendar-grid",
    "table",
    "detail-page",
    "toolbar",
    "tree",
    "tile-grid",
    "timeline",
    "sidebar",
    "tablist",
    "task-row",
    "quick-add",
    "code-editor",
    "canvas",
    "picture-view",
    "breadcrumb",
    "tabs",
    "list",
    "contact-row",
    "banner",
];

pub fn known() -> KnownBlocks {
    KnownBlocks::from_names(USED_BLOCKS).unwrap()
}

pub fn read(text: &str) -> Result<Description, DescriptionCode> {
    read_with(text, ReadLimits::default())
}

pub fn read_with(text: &str, limits: ReadLimits) -> Result<Description, DescriptionCode> {
    read_description(text, &known(), limits).map_err(|refusal| refusal.code())
}

pub fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/tests/fixtures/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

/// A fixture of schema 4 with its `exec` line removed (schema 4 has no runner key; the byte copies still carry the old line).
pub fn fixture_without_exec(name: &str) -> String {
    fixture(name)
        .lines()
        .filter(|l| !l.starts_with("exec = "))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The smallest valid description: one source, one page with one block and one action on it.
pub const MINIMAL: &str = r#"
schema = 4
kind = "frontend"
id = "demo"
extends = "net.example.Demo"
title = "demo-title"

[[source]]
elem = "source:1"
n = 1
contract = "demo@>=0.1.0, <0.2.0"
type = "Demo"
scope = "all"

[[page]]
elem = "page:main"
page = "main"
frame = "workbench"

[[page.place]]
elem = "block:main/list"
at = "main"
block = "grid"
source = 1

[[action]]
elem = "action:add"
at = "block:main/list"
trigger = "activate"
source = 1
command = "demo.add"
"#;

pub fn minimal_with(from: &str, to: &str) -> String {
    assert!(MINIMAL.contains(from), "{from}");
    MINIMAL.replace(from, to)
}
