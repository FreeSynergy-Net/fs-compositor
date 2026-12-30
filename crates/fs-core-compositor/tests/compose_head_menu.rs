//! The head menu in the composed scene: its lines stay inside the window, the last shown column cannot be hidden, and an added column is
//! worded with the label of its column.
//!
//! Pattern: Example-based rows over the pure function `compose`.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;
mod table_support;

use fs_core_compositor::compose::{HeadMenu, compose};
use fs_core_compositor::description::ElementId;
use fs_core_engine::Point;
use table_support::{label, named_case};

/// The label of a node, empty when it has none (the blocks of this case are the table blocks: a menu line is drawn as the fallback block).
fn label_of(node: &fs_core_engine::Node) -> String {
    match table_support::slot_of(node, "label") {
        Some(fs_core_engine::SlotValue::Text(text)) => text.as_str().to_owned(),
        _ => String::new(),
    }
}

fn menu_at(x: i32, y: i32) -> HeadMenu {
    HeadMenu {
        place: ElementId::parse("block:grid").unwrap(),
        field: "title".to_owned(),
        at: Point { x, y },
    }
}

fn entries(composed: &fs_core_compositor::compose::Composed) -> Vec<&fs_core_engine::Node> {
    composed
        .scene()
        .root
        .children
        .iter()
        .filter(|node| label_of(node).starts_with("head-menu"))
        .collect()
}

#[test]
fn the_lines_stay_inside_the_window_near_the_edges() {
    let mut case = named_case();
    case.menu.head_menu = Some(menu_at(10_000, 10_000));
    let composed = compose(&case.input()).unwrap();
    let lines = entries(&composed);
    assert!(lines.len() >= 3, "{} lines", lines.len());
    for line in lines {
        let (x, y) = (i64::from(line.geometry.x()), i64::from(line.geometry.y()));
        assert!(
            x >= 0 && x + i64::from(line.geometry.width()) <= 400,
            "x {x}"
        );
        assert!(
            y >= 0 && y + i64::from(line.geometry.height()) <= 400,
            "y {y}"
        );
    }
}

#[test]
fn a_menu_at_a_head_hides_the_column_but_never_the_last_one() {
    let mut case = named_case();
    case.menu.head_menu = Some(menu_at(20, 60));
    let composed = compose(&case.input()).unwrap();
    let first = label(entries(&composed)[0]);
    assert_eq!(first, "head-menu-hide", "three columns: hiding is offered");
    // a layout that shows only `title`: the last shown column cannot be hidden
    case.settings = fs_core_compositor::compose::ComposeSettings::standard().with_grid_layout(
        &fs_object_grid_layout::GridKey::parse("net.freesynergy.Tasks/table-record/tasks").unwrap(),
        "title\ndue hidden\nprogress hidden\n",
    );
    let composed = compose(&case.input()).unwrap();
    let words: Vec<String> = entries(&composed).into_iter().map(label).collect();
    assert!(!words.contains(&"head-menu-hide".to_owned()), "{words:?}");
    assert!(
        words.iter().any(|w| w.starts_with("head-menu-add ")),
        "the hidden columns can be added: {words:?}"
    );
}
