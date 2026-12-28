//! Rows of compose through the compositor: two programs in ONE compositor, drawn through the engine contract with their own surfaces,
//! `forget` only for the closed one, input routed per window into exactly one action request, the sources read bound to the window, the
//! door and the engine refusing.
//!
//! Pattern: Example-based rows over fakes of the ports.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;
mod windows_support;

use compose_support::{RECORDS, TASK_ID_2, TASKS, read, task_form};
use fs_core_engine_contract::{Gesture, Point, RawInput, TrustedNodeId};
use fs_core_value::Reference;
use fs_engine_compositor::windows::{CompositorEvent, CompositorLimits, InputOutcome};
use fs_engine_compositor_contract::{Engine, EngineCode};
use fs_engine_compositor_sources::{Admitted, FormData, ModuleName, Need};
use windows_support::{
    Fakes, code, description, fakes_described, frontend, other_frontend, person, request, target_of,
};

fn tasks_frontend() -> fs_engine_compositor_contract::FrontendRef {
    frontend()
}

fn setup() -> Fakes {
    let fake = fakes_described(
        CompositorLimits::standard(),
        vec![
            (tasks_frontend(), read(TASKS)),
            (other_frontend(), description()),
        ],
    );
    fake.link.admit_everywhere(
        Admitted {
            module: ModuleName::parse("tasks").unwrap(),
            need: Need::at_least(1),
        },
        1,
        vec![FormData {
            form: task_form(),
            pages: vec![RECORDS.as_bytes().to_vec()],
        }],
    );
    fake
}

fn press(x: i32, y: i32) -> RawInput {
    RawInput {
        position: Some(Point { x, y }),
        gesture: Gesture::Press(Point { x, y }),
    }
}

#[test]
fn two_programs_in_one_compositor_are_both_drawn_on_their_own_surfaces() {
    let fake = setup();
    let anna = person(1);
    let a = fake.compositor.as_subject(anna.clone());
    let first = a.open(request(&anna)).unwrap();
    let second = a.open_target(None, target_of(other_frontend())).unwrap();
    assert_ne!(first, second);
    let log = fake.draw.log();
    assert_eq!(log.drawn.len(), 2);
    assert_ne!(log.drawn[0], log.drawn[1], "one surface per window");
    let scenes = fake.engine.drawn();
    assert_eq!(
        scenes[0].root.children[0].children.len(),
        2,
        "the tasks window shows its two records"
    );
    assert!(
        scenes[1]
            .root
            .children
            .iter()
            .filter(|n| n.block.as_str() != "menu-bar")
            .all(|n| n.children.is_empty()),
        "the other program has no records"
    );
    assert_eq!(
        scenes[0].trusted.frame().unwrap().program.as_str(),
        "calendar",
        "the identity is the package name of the frontend reference"
    );
    assert!(scenes[1].trusted.frame().is_some());
}

#[test]
fn closing_one_window_forgets_only_its_surface() {
    let fake = setup();
    let anna = person(1);
    let a = fake.compositor.as_subject(anna.clone());
    let first = a.open(request(&anna)).unwrap();
    let second = a.open_target(None, target_of(other_frontend())).unwrap();
    let surfaces = fake.draw.log().drawn;
    a.close(first).unwrap();
    assert_eq!(fake.draw.log().forgotten, [surfaces[0]]);
    a.raise(second).unwrap();
    assert_eq!(
        fake.draw.log().drawn.last(),
        Some(&surfaces[1]),
        "raise draws the same surface again"
    );
    a.close(second).unwrap();
    assert_eq!(fake.draw.log().forgotten, [surfaces[0], surfaces[1]]);
}

#[test]
fn navigating_draws_the_same_surface_with_the_new_frontend() {
    let fake = setup();
    let anna = person(1);
    let a = fake.compositor.as_subject(anna.clone());
    let window = a.open(request(&anna)).unwrap();
    a.open_target(Some(window), target_of(other_frontend()))
        .unwrap();
    let log = fake.draw.log();
    assert_eq!(log.drawn[0], log.drawn[1]);
    assert_eq!(
        fake.engine.drawn()[1].root.children[0].children,
        [] as [fs_core_engine_contract::Node; 0]
    );
}

#[test]
fn a_press_on_an_item_hands_exactly_one_request_for_that_window() {
    let fake = setup();
    let (anna, ben) = (person(1), person(2));
    let a = fake.compositor.as_subject(anna.clone());
    let window = a.open(request(&anna)).unwrap();
    let outcome = a.input(window, press(10, 60)).unwrap();
    let handed = fake.sink.handed();
    assert_eq!(handed.len(), 1);
    assert_eq!(handed[0].subject, anna);
    assert_eq!(handed[0].request.window, window);
    assert_eq!(handed[0].request.word().as_str(), "tasks.open");
    assert_eq!(
        handed[0].request.record,
        Some(Reference::parse(TASK_ID_2).unwrap())
    );
    assert!(handed[0].request.confirm);
    assert_eq!(outcome, InputOutcome::HandedOff(handed[0].request.clone()));
    // Another subject cannot press into this window.
    let b = fake.compositor.as_subject(ben);
    assert_eq!(
        code(b.input(window, press(10, 60))),
        EngineCode::WindowUnknown
    );
    assert_eq!(fake.sink.handed().len(), 1);
}

#[test]
fn input_is_per_window_a_press_in_another_window_never_reaches_this_windows_nodes() {
    let fake = setup();
    let anna = person(1);
    let a = fake.compositor.as_subject(anna.clone());
    let tasks = a.open(request(&anna)).unwrap();
    let other = a.open_target(None, target_of(other_frontend())).unwrap();
    // The same position that hits an item of the tasks window hits no command in the other window.
    assert_eq!(
        a.input(other, press(10, 60)).unwrap(),
        InputOutcome::Ignored
    );
    assert_eq!(
        fake.sink.handed(),
        [] as [fs_engine_compositor_kit::HandedOff; 0]
    );
    assert!(matches!(
        a.input(tasks, press(10, 60)).unwrap(),
        InputOutcome::HandedOff(_)
    ));
    assert_eq!(fake.sink.handed().len(), 1);
}

#[test]
fn other_gestures_and_misses_hand_nothing_and_the_frame_is_the_compositors() {
    let fake = setup();
    let anna = person(1);
    let a = fake.compositor.as_subject(anna.clone());
    let window = a.open(request(&anna)).unwrap();
    let release = RawInput {
        position: Some(Point { x: 10, y: 60 }),
        gesture: Gesture::Release(Point { x: 10, y: 60 }),
    };
    assert_eq!(a.input(window, release).unwrap(), InputOutcome::Ignored);
    assert_eq!(
        a.input(window, press(10, 500)).unwrap(),
        InputOutcome::Ignored,
        "a miss is dropped"
    );
    let bar = a.input(window, press(10, 5)).unwrap();
    assert!(matches!(
        bar,
        InputOutcome::Trusted(CompositorEvent::Trusted { event, .. }) if event.node == TrustedNodeId::SAFE_ZONE
    ));
    assert_eq!(
        fake.sink.handed(),
        [] as [fs_engine_compositor_kit::HandedOff; 0]
    );
}

#[test]
fn records_come_only_from_the_link_admitted_for_that_window() {
    let fake = fakes_described(
        CompositorLimits::standard(),
        vec![(tasks_frontend(), read(TASKS))],
    );
    // The first window of the first subject gets the nonce 1 and the sequence 1 (the deterministic source of the kit).
    let mut bytes = [0_u8; 16];
    bytes[7] = 1;
    bytes[15] = 1;
    bytes[6] = 0x70;
    bytes[8] = 0x80;
    fake.link.admit(
        fs_engine_compositor_sources::WindowId(fs_core_value::ObjectId::from_bytes(bytes).unwrap()),
        Admitted {
            module: ModuleName::parse("tasks").unwrap(),
            need: Need::at_least(1),
        },
        1,
        vec![FormData {
            form: task_form(),
            pages: vec![RECORDS.as_bytes().to_vec()],
        }],
    );
    let anna = person(1);
    let a = fake.compositor.as_subject(anna.clone());
    a.open(request(&anna)).unwrap();
    a.open(request(&anna)).unwrap();
    let scenes = fake.engine.drawn();
    assert_eq!(
        scenes[0].root.children[0].children.len(),
        2,
        "admitted window: records"
    );
    assert!(
        scenes[1].root.children[0].children.is_empty(),
        "the second window is not admitted: no records"
    );
}

#[test]
fn the_door_still_gates_everything_nothing_is_drawn_for_a_denied_open() {
    let fake = setup();
    let anna = person(1);
    fake.door.deny(anna.clone());
    let a = fake.compositor.as_subject(anna.clone());
    assert!(a.open(request(&anna)).is_err());
    assert!(a.open_target(None, target_of(other_frontend())).is_err());
    assert_eq!(
        fake.draw.log().drawn,
        [] as [fs_core_engine_contract::DrawTarget; 0]
    );
}

#[test]
fn a_block_the_engine_cannot_draw_refuses_the_open_with_its_reason_and_draws_nothing() {
    let fake = fakes_described(
        CompositorLimits::standard(),
        vec![(
            tasks_frontend(),
            read(&compose_support::tasks_with_block("banner")),
        )],
    );
    let anna = person(1);
    let a = fake.compositor.as_subject(anna.clone());
    let refusal = a.open(request(&anna)).unwrap_err();
    assert_eq!(refusal.code(), EngineCode::ComposeFailed);
    assert_eq!(
        refusal
            .params()
            .find(|(key, _)| *key == "reason")
            .map(|(_, value)| value),
        Some(&fs_core_code::Param::Text("block-unsupported".to_owned()))
    );
    assert_eq!(
        fake.draw.log().drawn,
        [] as [fs_core_engine_contract::DrawTarget; 0]
    );
    assert!(
        a.status().windows.is_empty(),
        "a refused open changes nothing"
    );
}
