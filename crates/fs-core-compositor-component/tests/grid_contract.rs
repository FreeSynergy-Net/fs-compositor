//! The golden row of the block `grid`: a released contract is frozen, so every part, state, variant and slot named here stays, with its kind and its need;
//! an addition passes, a removal, a rename or an optional-to-required change is red.
//!
//! Pattern: Golden master (a superset check) - the list below is the contract as it stands; it only grows.

use fs_core_compositor_component::{Block, BlockName, Catalog, SlotKind};

fn grid() -> Block {
    let catalog = Catalog::first_light();
    let name = BlockName::parse("grid").expect("a block name");
    catalog.get(&name).expect("the block grid").clone()
}

#[test]
fn the_parts_states_and_variants_of_the_grid_stay() {
    let grid = grid();
    // the menu of a head is drawn as nodes of the engine block `menu-entry` (one name only): it is no part of the grid, and `checked` and
    // `locked` are not states of the grid but flags of those nodes
    for part in ["head-menu", "head-menu-entry"] {
        assert!(
            !grid.has_part(part),
            "{part} is a second name of menu-entry"
        );
    }
    for state in ["checked", "locked"] {
        assert!(!grid.has_state(state), "{state} belongs to the entry");
    }
    for part in [
        "root",
        "head",
        "sort",
        "row",
        "row-head",
        "cell",
        "mark",
        "glyph",
        "edge",
        "empty",
        "failed",
        "position",
        "scrollbar-x",
        "scrollbar-y",
        "thumb",
        "gap",
        "ghost",
        "guide",
        "readout",
    ] {
        assert!(grid.has_part(part), "part {part}");
    }
    for state in [
        "selected",
        "hover",
        "focus",
        "current",
        "open",
        "busy",
        "resizing",
        "reordering",
        "clipped",
    ] {
        assert!(grid.has_state(state), "state {state}");
    }
    for variant in ["sortable", "cells-hold", "headless"] {
        assert!(
            grid.variants.iter().any(|v| v == variant),
            "variant {variant}"
        );
    }
    assert!(grid.reports.iter().any(|r| r == "choice"));
}

#[test]
fn the_slots_of_the_grid_stay_with_their_kind_and_need() {
    let grid = grid();
    for (name, kind, required) in [
        ("columns", SlotKind::Grouping, true),
        ("rows", SlotKind::Records, true),
        ("activate", SlotKind::Command, false),
        ("menu", SlotKind::Command, false),
        ("head-menu", SlotKind::Command, false),
        ("fields", SlotKind::Grouping, false),
        ("head-menu-entries", SlotKind::Records, false),
        ("drag-column", SlotKind::Value, false),
        ("drag-x", SlotKind::Value, false),
        ("drag-grab", SlotKind::Value, false),
        ("resize-column", SlotKind::Value, false),
        ("resize-width", SlotKind::Value, false),
        ("drop-index", SlotKind::Value, false),
        ("sort-mark-ascending", SlotKind::Value, false),
        ("sort-mark-descending", SlotKind::Value, false),
        ("gap-x", SlotKind::Value, false),
        ("gap-width", SlotKind::Value, false),
    ] {
        let slot = grid.slot(name).unwrap_or_else(|| panic!("slot {name}"));
        assert_eq!(slot.kind, kind, "kind of {name}");
        assert_eq!(slot.required, required, "need of {name}");
    }
    assert_eq!(grid.slot("menu").and_then(|s| s.repeat), Some(8));
    assert_eq!(grid.slot("head-menu").and_then(|s| s.repeat), Some(8));
    assert_eq!(
        grid.slot("head-menu-entries").and_then(|s| s.repeat),
        Some(32)
    );
}
