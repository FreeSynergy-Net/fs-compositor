//! The columns of a table that names its grid, through the window table and the fakes of the ports: a click on a head sorts, a drag of the
//! right border resizes the column, a drag of the head moves it; the window is drawn again with it and the host is told the new layout when the
//! pointer lets go.
//!
//! Pattern: Example-based rows over the window table (the pointer positions are the engine's raw input).
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;
mod table_support;
mod windows_support;

use fs_core_compositor::windows::{CompositorLimits, InputOutcome};
use fs_core_compositor_contract::Engine;
use fs_core_compositor_sources::{Admitted, FormData, ModuleName, Need};
use fs_core_engine::{Gesture, Node, Point, RawInput, SlotName, SlotValue};
use table_support::{DESCRIPTION, RECORDS};
use windows_support::{Fakes, fakes_described, frontend, person, read_text, request};

/// The compose case of the same table (no window table), to ask the composed window what a menu line would do.
fn table_case() -> compose_support::Case {
    let mut case = table_support::case();
    let described = DESCRIPTION.replace(
        "block = \"table\"\nsource = 1\n",
        "block = \"table\"\nsource = 1\nset = { grid = \"tasks\" }\n",
    );
    let known =
        fs_core_compositor::description::KnownBlocks::from_names(table_support::BLOCKS).unwrap();
    case.description = fs_core_compositor::description::read_description(
        &described,
        &known,
        fs_core_compositor::description::ReadLimits::default(),
    )
    .unwrap();
    case
}

fn setup() -> Fakes {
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
            pages: vec![RECORDS.as_bytes().to_vec()],
        }],
    );
    fake
}

fn raw(gesture: Gesture, at: Point) -> RawInput {
    RawInput {
        position: Some(at),
        gesture,
    }
}

fn find<'a>(node: &'a Node, block: &str) -> Option<&'a Node> {
    if node.block.as_str() == block {
        return Some(node);
    }
    node.children.iter().find_map(|child| find(child, block))
}

fn list<'a>(node: &'a Node, name: &str) -> &'a [Node] {
    let wanted = SlotName::parse(name).unwrap();
    match node.slots.iter().find(|slot| slot.name == wanted) {
        Some(slot) => match &slot.value {
            SlotValue::List(items) => items,
            other => panic!("{name}: {other:?}"),
        },
        None => &[],
    }
}

fn text_of(node: &Node) -> String {
    match node
        .slots
        .iter()
        .find(|slot| slot.name == SlotName::parse("label").unwrap())
        .map(|slot| &slot.value)
    {
        Some(SlotValue::Text(text)) => text.as_str().to_owned(),
        other => panic!("label: {other:?}"),
    }
}

/// The heads (label, left, width) and the first cell of each row of the table in the last scene the engine drew.
fn drawn(fake: &Fakes) -> (Vec<(String, i32, u32)>, Vec<String>) {
    let scene = fake.engine.drawn().last().cloned().expect("a scene");
    let table = find(&scene.root, "table").expect("the table");
    let heads = list(table, "columns")
        .iter()
        .map(|head| (text_of(head), head.geometry.x(), head.geometry.width()))
        .collect();
    let rows = list(table, "rows")
        .iter()
        .map(|row| text_of(&list(row, "cells")[0]))
        .collect();
    (heads, rows)
}

fn point(x: i32, fake: &Fakes) -> Point {
    let scene = fake.engine.drawn().last().cloned().expect("a scene");
    let table = find(&scene.root, "table").expect("the table");
    Point {
        x,
        y: list(table, "columns")[0].geometry.y() + 1,
    }
}

#[test]
fn a_click_on_a_head_sorts_and_a_second_click_turns_it_round() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (heads, rows) = drawn(&fake);
    assert_eq!(rows, ["Buy bread", "Call Ben", "Water plants"]);
    let at = point(heads[0].1 + 10, &fake);
    for expected in [
        ["Buy bread", "Call Ben", "Water plants"],
        ["Water plants", "Call Ben", "Buy bread"],
    ] {
        let down = view.input(window, raw(Gesture::Press(at), at)).unwrap();
        assert_eq!(down, InputOutcome::Ignored);
        let up = view.input(window, raw(Gesture::Release(at), at)).unwrap();
        assert_eq!(up, InputOutcome::Ignored, "a sort tells the host nothing");
        assert_eq!(drawn(&fake).1, expected);
    }
}

#[test]
fn a_drag_of_the_border_resizes_the_column_and_tells_the_host_on_the_release() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (heads, _) = drawn(&fake);
    let (name, left, width) = heads[0].clone();
    assert_eq!(name, "title");
    let border = point(left + i32::try_from(width).unwrap() - 2, &fake);
    view.input(window, raw(Gesture::Press(border), border))
        .unwrap();
    let to = point(left + 250, &fake);
    let moved = view.input(window, raw(Gesture::Move(to), to)).unwrap();
    assert_eq!(
        moved,
        InputOutcome::Ignored,
        "the moves tell the host nothing"
    );
    assert_eq!(
        drawn(&fake).0[0].2,
        250,
        "the column is as wide as the pointer is far"
    );
    let up = view.input(window, raw(Gesture::Release(to), to)).unwrap();
    let InputOutcome::GridLayoutChanged { key, text } = up else {
        panic!("the host is told the layout: {up:?}");
    };
    assert_eq!(key.as_str(), "net.freesynergy.Tasks/table-record/tasks");
    assert!(text.contains("title width=250"), "{text}");
}

#[test]
fn a_drag_of_a_head_moves_the_column() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (heads, _) = drawn(&fake);
    let last = &heads[2];
    let from = point(heads[0].1 + 10, &fake);
    let to = point(last.1 + i32::try_from(last.2).unwrap() - 3, &fake);
    view.input(window, raw(Gesture::Press(from), from)).unwrap();
    view.input(window, raw(Gesture::Move(to), to)).unwrap();
    let up = view.input(window, raw(Gesture::Release(to), to)).unwrap();
    let InputOutcome::GridLayoutChanged { text, .. } = up else {
        panic!("the host is told the layout: {up:?}");
    };
    assert!(
        text.starts_with("due"),
        "the column moved to the end: {text}"
    );
    let names: Vec<String> = drawn(&fake).0.into_iter().map(|h| h.0).collect();
    assert_eq!(names, ["due", "progress", "title"]);
}

#[test]
fn a_column_can_be_hidden_and_added_again_by_the_layout_it_makes() {
    use fs_core_compositor::compose::compose;
    use fs_core_compositor::description::ElementId;
    let mut case = table_case();
    let place = ElementId::parse("block:grid").unwrap();
    let composed = compose(&case.input()).unwrap();
    assert!(composed.can_change(&place));
    let hidden = composed
        .hidden_layout(&place, "due", true)
        .expect("a change");
    assert_eq!(hidden.layout.to_text(), "title\ndue hidden\nprogress\n");
    case.menu.grid.insert(place.clone(), hidden.layout);
    let composed = compose(&case.input()).unwrap();
    assert_eq!(
        composed.hidden_fields(&place),
        ["due"],
        "the line of the menu 'add column'"
    );
    let shown = composed
        .hidden_layout(&place, "due", false)
        .expect("a change");
    assert_eq!(shown.layout.to_text(), "title\ndue\nprogress\n");
    assert!(composed.hidden_layout(&place, "nothing", true).is_none());
}

#[test]
fn a_layout_the_host_refused_is_forgotten_and_the_window_is_drawn_as_before() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (heads, _) = drawn(&fake);
    let (left, width) = (heads[0].1, heads[0].2);
    let border = point(left + i32::try_from(width).unwrap() - 2, &fake);
    let to = point(left + 250, &fake);
    view.input(window, raw(Gesture::Press(border), border))
        .unwrap();
    view.input(window, raw(Gesture::Move(to), to)).unwrap();
    let up = view.input(window, raw(Gesture::Release(to), to)).unwrap();
    let InputOutcome::GridLayoutChanged { key, .. } = up else {
        panic!("the host is told the layout: {up:?}");
    };
    assert_eq!(drawn(&fake).0[0].2, 250, "drawn with the new layout");
    view.layout_refused(window, &key).unwrap();
    assert_eq!(drawn(&fake).0[0].2, width, "the refused layout is gone");
    // telling it twice changes nothing and is no error
    view.layout_refused(window, &key).unwrap();
}

#[test]
fn a_drag_that_ends_without_a_release_gives_back_what_the_host_was_never_told() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (heads, _) = drawn(&fake);
    let (left, width) = (heads[0].1, heads[0].2);
    let border = point(left + i32::try_from(width).unwrap() - 2, &fake);
    let to = point(left + 250, &fake);
    view.input(window, raw(Gesture::Press(border), border))
        .unwrap();
    view.input(window, raw(Gesture::Move(to), to)).unwrap();
    assert_eq!(drawn(&fake).0[0].2, 250, "drawn while the pointer drags");
    let lost = RawInput {
        position: None,
        gesture: Gesture::FocusOut,
    };
    let outcome = view.input(window, lost).unwrap();
    assert_eq!(outcome, InputOutcome::Ignored, "the host is told nothing");
    assert_eq!(
        drawn(&fake).0[0].2,
        width,
        "the layout nobody was told of is gone"
    );
    // a later move is no drag any more
    view.input(window, raw(Gesture::Move(to), to)).unwrap();
    assert_eq!(drawn(&fake).0[0].2, width);
}
