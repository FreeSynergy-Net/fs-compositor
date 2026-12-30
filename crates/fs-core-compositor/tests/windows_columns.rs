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

use fs_core_compositor::windows::InputOutcome;
use fs_core_compositor_contract::Engine;
use fs_core_engine::{Gesture, Point, RawInput};
use table_support::DESCRIPTION;
#[path = "windows_support/grid.rs"]
mod grid;
use grid::{drawn, point, raw, setup};
use windows_support::{person, request};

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
    let to = point(left + 248, &fake); // the pointer went down 2 px left of the border: 248 + 2 = 250 wide
    let moved = view.input(window, raw(Gesture::Move(to), to)).unwrap();
    assert_eq!(
        moved,
        InputOutcome::Ignored,
        "the moves tell the host nothing"
    );
    assert_eq!(
        drawn(&fake).0[0].2,
        250,
        "the column is as wide as the pointer plus the grab offset is far"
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
    let to = point(left + 248, &fake); // the pointer went down 2 px left of the border: 248 + 2 = 250 wide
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
    let to = point(left + 248, &fake); // the pointer went down 2 px left of the border: 248 + 2 = 250 wide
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

#[test]
fn a_double_click_on_a_border_fits_the_column_to_what_the_engine_measures() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (heads, _) = drawn(&fake);
    let (left, width) = (heads[0].1, heads[0].2);
    let border = point(left + i32::try_from(width).unwrap() - 2, &fake);
    // an engine that cannot measure changes nothing
    let double = |at: Point| raw(Gesture::DoubleClick(at), at);
    assert_eq!(
        view.input(window, double(border)).unwrap(),
        InputOutcome::Ignored
    );
    assert_eq!(drawn(&fake).0[0].2, width, "nothing changed");
    fake.draw.answer_fit_width(Some(300));
    let outcome = view.input(window, double(border)).unwrap();
    assert!(
        matches!(outcome, InputOutcome::GridLayoutChanged { .. }),
        "the host is told: {outcome:?}"
    );
    assert_eq!(
        drawn(&fake).0[0].2,
        300,
        "the column is as wide as measured"
    );
    // a double click in the middle of a head is no fit
    let middle = point(left + 10, &fake);
    assert_eq!(
        view.input(window, double(middle)).unwrap(),
        InputOutcome::Ignored
    );
}

#[test]
fn a_click_on_the_border_band_without_a_move_changes_nothing() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (heads, _) = drawn(&fake);
    let (left, width) = (heads[0].1, heads[0].2);
    // the last pixels of the head are the border band: a press there and a release at once is a click, not a resize
    let border = point(left + i32::try_from(width).unwrap() - 3, &fake);
    view.input(window, raw(Gesture::Press(border), border))
        .unwrap();
    let outcome = view
        .input(window, raw(Gesture::Release(border), border))
        .unwrap();
    assert_eq!(
        outcome,
        InputOutcome::Ignored,
        "the host is told nothing: no width was set"
    );
    assert_eq!(drawn(&fake).0[0].2, width, "the column keeps its width");
    // a drag from the same place moves the border by what the pointer moved, not to where the pointer is
    view.input(window, raw(Gesture::Press(border), border))
        .unwrap();
    let to = point(border.x + 40, &fake);
    view.input(window, raw(Gesture::Move(to), to)).unwrap();
    assert_eq!(drawn(&fake).0[0].2, width + 40, "the grab offset is kept");
}

#[test]
fn a_double_click_while_a_border_is_held_is_no_fit_and_the_drag_goes_on() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let (heads, _) = drawn(&fake);
    let (left, width) = (heads[0].1, heads[0].2);
    let border = point(left + i32::try_from(width).unwrap() - 2, &fake);
    fake.draw.answer_fit_width(Some(77));
    view.input(window, raw(Gesture::Press(border), border))
        .unwrap();
    let held = view
        .input(window, raw(Gesture::DoubleClick(border), border))
        .unwrap();
    assert_eq!(
        held,
        InputOutcome::Ignored,
        "no fit while the border is held"
    );
    let to = point(left + 148, &fake);
    view.input(window, raw(Gesture::Move(to), to)).unwrap();
    assert_eq!(drawn(&fake).0[0].2, 150, "the drag was not cleared");
}
