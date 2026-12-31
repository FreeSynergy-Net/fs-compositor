//! The copy of a grid through the window table and the fakes of the ports: a right click on a cell of the body opens the copy menu (a person
//! only), a press on a line builds the text from what the window drew and hands it to the clipboard of the engine, once.
//!
//! Pattern: Example-based rows over the window table (the pointer positions are the engine's raw input).
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;
mod table_support;
mod windows_support;

#[path = "windows_support/grid.rs"]
mod grid;

use fs_core_compositor::windows::{Actor, ActorKind, ActorName, InputOutcome};
use fs_core_compositor_contract::Engine;
use fs_core_engine::{Gesture, Node, Point};
use grid::{find, list, raw, setup};
use windows_support::{Fakes, person, request};

/// The middle of the cell `column` of the row `row` of the table in the last scene.
fn cell(fake: &Fakes, row: usize, column: usize) -> Point {
    let scene = fake.engine.drawn().last().cloned().expect("a scene");
    let table = find(&scene.root, "table").expect("the table");
    let node: &Node = &list(&list(table, "rows")[row], "cells")[column];
    Point {
        x: node.geometry.x() + 3,
        y: node.geometry.y() + 3,
    }
}

/// The words of the menu lines (children of the root that are menu entries with a label) and the place of each.
fn lines(fake: &Fakes) -> Vec<(String, Point)> {
    let scene = fake.engine.drawn().last().cloned().expect("a scene");
    scene
        .root
        .children
        .iter()
        .filter(|node| node.block.as_str() == "menu-entry")
        .filter(|node| node.slots.iter().any(|slot| slot.name.as_str() == "label"))
        .map(|node| {
            (
                grid::text_of(node),
                Point {
                    x: node.geometry.x() + 5,
                    y: node.geometry.y() + 5,
                },
            )
        })
        .collect()
}

fn press_line(fake: &Fakes, label: &str) -> Point {
    let all = lines(fake);
    all.iter()
        .find(|(text, _)| text == label)
        .unwrap_or_else(|| panic!("no line {label:?}: {all:?}"))
        .1
}

#[test]
fn a_person_copies_the_cell_the_row_and_the_column_and_the_menu_closes() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let on_cell = cell(&fake, 0, 0);
    view.input(window, raw(Gesture::ContextRequest(on_cell), on_cell))
        .unwrap();
    let words: Vec<String> = lines(&fake).into_iter().map(|(text, _)| text).collect();
    assert_eq!(words, ["Copy cell", "Copy row", "Copy column"]);
    let at = press_line(&fake, "Copy cell");
    let outcome = view.input(window, raw(Gesture::Press(at), at)).unwrap();
    assert_eq!(outcome, InputOutcome::Ignored);
    assert!(lines(&fake).is_empty(), "the menu closed");
    let copied = fake.engine.copied();
    assert_eq!(copied.len(), 1, "one copy, on the press");
    assert_eq!(copied[0].1.as_str(), "Buy bread");
    // the row: the cells of the row joined by a tab
    view.input(window, raw(Gesture::ContextRequest(on_cell), on_cell))
        .unwrap();
    let at = press_line(&fake, "Copy row");
    view.input(window, raw(Gesture::Press(at), at)).unwrap();
    let row = fake.engine.copied().pop().expect("a copy").1;
    assert!(
        row.as_str().starts_with("Buy bread\t") && !row.as_str().contains('\n'),
        "{row:?}"
    );
    // the column: one line per row drawn
    view.input(window, raw(Gesture::ContextRequest(on_cell), on_cell))
        .unwrap();
    let at = press_line(&fake, "Copy column");
    view.input(window, raw(Gesture::Press(at), at)).unwrap();
    let column = fake.engine.copied().pop().expect("a copy").1;
    assert_eq!(
        column.as_str(),
        "title\nBuy bread\nCall Ben\nWater plants",
        "the title of the column, then its cells"
    );
}

#[test]
fn an_ai_seat_gets_no_copy_menu_and_copies_nothing() {
    let fake = setup();
    let anna = person(1);
    let ai = Actor::new(ActorKind::Ai, ActorName::parse("assistant").unwrap());
    let view = fake.compositor.as_delegated(anna.clone(), ai);
    let window = view.open(request(&anna)).unwrap();
    let on_cell = cell(&fake, 0, 0);
    view.input(window, raw(Gesture::ContextRequest(on_cell), on_cell))
        .unwrap();
    assert!(lines(&fake).is_empty(), "no entry for an AI seat");
    assert!(fake.engine.copied().is_empty(), "nothing was copied");
}

#[test]
fn a_press_elsewhere_copies_nothing() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let on_cell = cell(&fake, 1, 0);
    view.input(window, raw(Gesture::ContextRequest(on_cell), on_cell))
        .unwrap();
    let away = Point { x: 2000, y: 2000 };
    view.input(window, raw(Gesture::Press(away), away)).unwrap();
    assert!(lines(&fake).is_empty(), "the menu closed");
    assert!(fake.engine.copied().is_empty(), "nothing was copied");
}

/// The case of `grid::setup` with the field `due` marked as a secret by the page of the source.
fn setup_with_secret_due() -> Fakes {
    use fs_core_compositor::windows::CompositorLimits;
    use fs_core_compositor_sources::{Admitted, FormData, ModuleName, Need};
    use table_support::{DESCRIPTION, RECORDS};
    use windows_support::{fakes_described, frontend, read_text};
    let described = DESCRIPTION.replace(
        "block = \"table\"\nsource = 1\n",
        "block = \"table\"\nsource = 1\nset = { grid = \"tasks\" }\n",
    );
    let fake = fakes_described(
        CompositorLimits::standard(),
        vec![(frontend(), read_text(&described))],
    );
    fake.link.admit_everywhere(
        Admitted {
            module: ModuleName::parse("tasks").unwrap(),
            need: Need::at_least(1),
        },
        1,
        vec![FormData {
            form: compose_support::task_form(),
            pages: vec![format!("secret = [\"due\"]\n{RECORDS}").into_bytes()],
        }],
    );
    fake
}

#[test]
fn a_secret_field_is_never_copied_neither_as_a_cell_nor_in_a_row_nor_in_a_column() {
    let fake = setup_with_secret_due();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (heads, _) = grid::drawn(&fake);
    let due = heads
        .iter()
        .position(|head| head.0 == "due")
        .expect("the column due is drawn");
    let on_secret = cell(&fake, 0, due);
    view.input(window, raw(Gesture::ContextRequest(on_secret), on_secret))
        .unwrap();
    // the cell of a secret field has no copy of its own; the line does nothing
    let at = press_line(&fake, "Copy cell");
    view.input(window, raw(Gesture::Press(at), at)).unwrap();
    assert!(
        fake.engine.copied().is_empty(),
        "the secret cell was not copied"
    );
    // a row copy leaves the secret field out
    let on_title = cell(&fake, 0, 0);
    view.input(window, raw(Gesture::ContextRequest(on_title), on_title))
        .unwrap();
    let at = press_line(&fake, "Copy row");
    view.input(window, raw(Gesture::Press(at), at)).unwrap();
    let row = fake.engine.copied().pop().expect("a copy").1;
    assert!(
        !row.as_str().contains("monday"),
        "the secret value is not in the row: {row:?}"
    );
    assert_eq!(row.as_str().split('\t').count(), heads.len() - 1);
}

#[test]
fn a_secret_field_leaves_every_row_alike_so_the_columns_stay_aligned() {
    let fake = setup_with_secret_due();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (heads, _) = grid::drawn(&fake);
    let mut counts = Vec::new();
    for row in 0..3 {
        let on_title = cell(&fake, row, 0);
        view.input(window, raw(Gesture::ContextRequest(on_title), on_title))
            .unwrap();
        let at = press_line(&fake, "Copy row");
        view.input(window, raw(Gesture::Press(at), at)).unwrap();
        let text = fake.engine.copied().pop().expect("a copy").1;
        counts.push(text.as_str().split('\t').count());
    }
    assert_eq!(
        counts,
        vec![heads.len() - 1; 3],
        "every row has the same fields: the secret field is left out of all"
    );
}
