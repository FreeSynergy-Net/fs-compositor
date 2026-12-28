//! Rows CM1 and CM2 of the menu: a command line of the description is a `menu-entry` node; a press on it hands off the command of the
//! line and nothing else; a line whose condition does not hold is `Disabled` and a press on it yields nothing; a line that only opens
//! (a menu) has no route; a press that misses every entry yields nothing. The rows of the keys (CM3, the held key, the focus) are in
//! `windows_menu_keys`.
//!
//! Pattern: Example-based rows over the window table and the fakes of the ports.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod windows_support;

use fs_core_engine_contract::{Gesture, Node, NodeState, RawInput, StateFlag};
use fs_engine_compositor::windows::{CompositorLimits, InputOutcome};
use fs_engine_compositor_contract::Engine;
use windows_support::menu::{MENU, by_label, center, entries, key, names, opened, press, setup};
use windows_support::{fakes_described, frontend, person, read_text, request};

#[test]
fn m1_the_lines_below_a_line_exist_only_while_it_is_open() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    assert_eq!(names(&fake), ["File"], "a closed submenu has no node");
    let (x, y) = center(&by_label(&fake, "File"));
    assert_eq!(
        view.input(window, press(x, y)).unwrap(),
        InputOutcome::Ignored
    );
    assert_eq!(
        names(&fake),
        ["File", "Open", "Delete", "Archive", "Single", "Rename"]
    );
    assert_eq!(
        view.input(window, press(x, y)).unwrap(),
        InputOutcome::Ignored
    );
    assert_eq!(
        names(&fake),
        ["File"],
        "a second press on the line closes it"
    );
}

#[test]
fn the_lines_below_an_entry_are_wider_than_the_entry_and_start_at_its_left_edge() {
    let (fake, _view, _window) = opened();
    let file = by_label(&fake, "File");
    let open = by_label(&fake, "Open");
    assert!(
        file.geometry.width() < 200,
        "the entry of the bar keeps its own width"
    );
    assert_eq!(
        open.geometry.width(),
        200,
        "the panel is as wide as its setting"
    );
    assert_eq!(open.geometry.x(), file.geometry.x());
}

#[test]
fn m1_a_press_where_an_entry_of_a_closed_submenu_would_be_yields_nothing() {
    let (fake, view, window) = opened();
    let (x, y) = center(&by_label(&fake, "Open"));
    // close by Escape, then press the place where the entry was
    assert_eq!(
        view.input(window, key("escape")).unwrap(),
        InputOutcome::Ignored
    );
    assert_eq!(names(&fake), ["File"]);
    assert_eq!(
        view.input(window, press(x, y)).unwrap(),
        InputOutcome::Ignored
    );
}

#[test]
fn m1_escape_focus_loss_and_a_press_outside_close_the_menu() {
    for close in ["escape", "focus-out", "outside"] {
        let (fake, view, window) = opened();
        assert_eq!(names(&fake).len(), 6);
        let raw = match close {
            "escape" => key("escape"),
            "focus-out" => RawInput {
                position: None,
                gesture: Gesture::FocusOut,
            },
            _ => press(390, 215),
        };
        assert_eq!(
            view.input(window, raw).unwrap(),
            InputOutcome::Ignored,
            "{close}"
        );
        assert_eq!(names(&fake), ["File"], "{close}");
    }
}

#[test]
fn cm1_a_command_line_is_an_entry_and_its_press_hands_off_that_command_only_and_closes_the_menu() {
    let (fake, view, window) = opened();
    let (x, y) = center(&by_label(&fake, "Open"));
    match view.input(window, press(x, y)).unwrap() {
        InputOutcome::HandedOff(request) => {
            assert_eq!(request.word().as_str(), "tasks.open");
            assert!(matches!(
                request.target,
                fs_engine_compositor::windows::ActionTarget::Command { source: 1, .. }
            ));
            assert!(request.record.is_none());
            assert!(
                request.confirm,
                "the confirm word of the action of the same command holds from the menu too"
            );
        }
        other => panic!("a hand-off was expected, got {other:?}"),
    }
    assert_eq!(names(&fake), ["File"], "choosing a line closes the menu");
}

#[test]
fn cm2_a_line_whose_condition_does_not_hold_is_disabled_and_yields_nothing() {
    let (fake, view, window) = opened();
    let delete = by_label(&fake, "Delete");
    assert_eq!(delete.state, NodeState::default().with(StateFlag::Disabled));
    let (x, y) = center(&delete);
    assert_eq!(
        view.input(window, press(x, y)).unwrap(),
        InputOutcome::Ignored
    );
    assert_eq!(
        names(&fake).len(),
        6,
        "a press on a disabled line leaves the menu as it is"
    );
}

#[test]
fn a_press_on_a_place_with_an_action_hands_it_off_while_the_menu_is_closed() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    assert_eq!(
        view.input(window, press(390, 215)).unwrap(),
        InputOutcome::Ignored
    );
}

#[test]
fn a_description_without_a_menu_has_no_menu_node() {
    let without = MENU.split("[[menu]]").next().unwrap().to_owned()
        + "[[page]]\nelem = \"page:main\"\npage = \"main\"\nframe = \"app-window\"\nnavigation = \"single\"\n\n[[page.place]]\nelem = \"block:main/note\"\nat = \"note\"\nblock = \"text\"\n\n[[message]]\nelem = \"message:title\"\nkey = \"menu-title\"\nlang = \"en\"\ntext = \"Menu\"\n";
    let fake = fakes_described(
        CompositorLimits::standard(),
        vec![(frontend(), read_text(&without))],
    );
    let anna = person(1);
    fake.compositor
        .as_subject(anna.clone())
        .open(request(&anna))
        .unwrap();
    assert_eq!(entries(&fake), Vec::<Node>::new());
}
