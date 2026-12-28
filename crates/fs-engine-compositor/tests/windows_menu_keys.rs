//! Rows CM3 of the menu: a window shortcut hands off the command of its menu line (also while the menu is open, which it closes), a key no
//! line has yields nothing, a held key hands off on the first press only, a focused text field takes what is typed and Tab moves the focus.
//!
//! Pattern: Example-based rows over the window table and the fakes of the ports.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod windows_support;

use fs_core_engine_contract::{BlockName, Gesture, Node, RawInput, StateFlag};
use fs_engine_compositor::windows::InputOutcome;
use fs_engine_compositor_contract::Engine;
use windows_support::menu::{center, key, names, opened, press, setup, walk};
use windows_support::{Fakes, person, request};

fn closed() -> (
    Fakes,
    fs_engine_compositor::windows::StampedView<windows_support::TestPorts>,
    fs_engine_compositor_contract::WindowRef,
) {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    (fake, view, window)
}

fn handed(outcome: InputOutcome) -> (String, bool) {
    match outcome {
        InputOutcome::HandedOff(request) => (request.word().as_str().to_owned(), request.confirm),
        other => panic!("a hand-off was expected, got {other:?}"),
    }
}

#[test]
fn cm3_a_window_shortcut_with_no_focused_node_hands_off_the_command_of_its_menu_line() {
    let (fake, view, window) = closed();
    assert_eq!(
        names(&fake),
        ["File"],
        "the menu is closed: the shortcut works anyway"
    );
    assert_eq!(
        handed(view.input(window, key("ctrl-o")).unwrap()),
        ("tasks.open".to_owned(), true)
    );
    // the same combination is the same however it is written or reported
    assert_eq!(
        handed(view.input(window, key("ctrl-shift-a")).unwrap()),
        ("tasks.archive".to_owned(), true),
        "the menu line itself carries the confirm word (no button declares this command)"
    );
    assert_eq!(
        handed(view.input(window, key("f2")).unwrap()),
        ("tasks.rename".to_owned(), false)
    );
}

#[test]
fn cm3_a_key_no_line_has_and_a_line_whose_condition_does_not_hold_yield_nothing() {
    let (_fake, view, window) = closed();
    assert_eq!(
        view.input(window, key("ctrl-q")).unwrap(),
        InputOutcome::Ignored
    );
    assert_eq!(
        view.input(window, key("f9")).unwrap(),
        InputOutcome::Ignored
    );
}

#[test]
fn cm3_a_shortcut_closes_an_open_menu() {
    let (fake, view, window) = opened();
    assert_eq!(names(&fake).len(), 6);
    handed(view.input(window, key("f2")).unwrap());
    assert_eq!(names(&fake), ["File"]);
}

fn field_node(fake: &Fakes) -> Node {
    let scene = fake.engine.drawn().last().cloned().expect("a scene");
    let mut all = Vec::new();
    walk(&scene.root, &mut all);
    let wanted = BlockName::parse("form-field").unwrap();
    all.into_iter()
        .find(|n| n.block == wanted)
        .cloned()
        .expect("the field is in the scene")
}

fn repeat(word: &str) -> RawInput {
    RawInput {
        position: None,
        gesture: Gesture::Key {
            key: fs_core_engine_contract::KeyName::parse(word).unwrap(),
            repeat: true,
        },
    }
}

#[test]
fn a_held_key_hands_off_on_the_first_press_only() {
    let (_fake, view, window) = closed();
    assert_eq!(
        handed(view.input(window, key("f2")).unwrap()),
        ("tasks.rename".to_owned(), false)
    );
    for _ in 0..3 {
        assert_eq!(
            view.input(window, repeat("f2")).unwrap(),
            InputOutcome::Ignored,
            "the automatic repeats of the held key yield nothing"
        );
    }
}

fn text_input(word: &str) -> RawInput {
    RawInput {
        position: None,
        gesture: Gesture::TextInput(fs_core_engine_contract::DisplayText::new(word).unwrap()),
    }
}

#[test]
fn cm3b_a_focused_text_field_types_plain_s_and_ctrl_s_still_yields_the_shortcut() {
    let (fake, view, window) = closed();
    assert!(
        !field_node(&fake).state.has(StateFlag::Focused),
        "nothing has the focus before a press"
    );
    // no focus: the key `s` is the shortcut of the line "Single"
    assert_eq!(
        handed(view.input(window, key("s")).unwrap()),
        ("tasks.single".to_owned(), false)
    );
    // a press on the field gives it the focus (the compositor owns the focus, the scene carries the flag)
    let (x, y) = center(&field_node(&fake));
    assert_eq!(
        view.input(window, press(x, y)).unwrap(),
        InputOutcome::Ignored
    );
    assert!(field_node(&fake).state.has(StateFlag::Focused));
    // typed text goes to the field and is nobody's shortcut
    assert_eq!(
        view.input(window, text_input("s")).unwrap(),
        InputOutcome::Ignored
    );
    // the key `s` of a typing node and the editing keys are the node's
    assert_eq!(view.input(window, key("s")).unwrap(), InputOutcome::Ignored);
    assert_eq!(
        view.input(window, key("backspace")).unwrap(),
        InputOutcome::Ignored
    );
    assert_eq!(
        view.input(window, key("ctrl-v")).unwrap(),
        InputOutcome::Ignored
    );
    // everything else falls through to the shortcuts: ctrl-o is the line "Open"
    assert_eq!(
        handed(view.input(window, key("ctrl-o")).unwrap()),
        ("tasks.open".to_owned(), true)
    );
}

#[test]
fn a_press_on_something_that_cannot_take_the_focus_takes_it_away() {
    let (fake, view, window) = closed();
    let (x, y) = center(&field_node(&fake));
    view.input(window, press(x, y)).unwrap();
    assert!(field_node(&fake).state.has(StateFlag::Focused));
    // the note place (no action, no focus)
    view.input(window, press(390, 60)).unwrap();
    assert!(!field_node(&fake).state.has(StateFlag::Focused));
}

fn focused_fields(fake: &Fakes) -> Vec<bool> {
    let scene = fake.engine.drawn().last().cloned().expect("a scene");
    let mut all = Vec::new();
    walk(&scene.root, &mut all);
    let wanted = BlockName::parse("form-field").unwrap();
    all.into_iter()
        .filter(|n| n.block == wanted)
        .map(|n| n.state.has(StateFlag::Focused))
        .collect()
}

#[test]
fn tab_moves_the_focus_through_the_places_that_take_it_and_wraps() {
    let (fake, view, window) = closed();
    assert_eq!(focused_fields(&fake), [false, false]);
    for (word, expected) in [
        ("tab", [true, false]),
        ("tab", [false, true]),
        ("tab", [true, false]),
        ("shift-tab", [false, true]),
        ("shift-tab", [true, false]),
    ] {
        assert_eq!(
            view.input(window, key(word)).unwrap(),
            InputOutcome::Ignored
        );
        assert_eq!(focused_fields(&fake), expected, "after {word}");
    }
}

#[test]
fn shift_tab_with_no_focus_starts_at_the_last_place() {
    let (fake, view, window) = closed();
    view.input(window, key("shift-tab")).unwrap();
    assert_eq!(focused_fields(&fake), [false, true]);
}
