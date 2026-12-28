//! Rows of the AI mark and of items without a record id: the mark follows the actor of every word of a window and stays until the
//! window closes; an item without a record id has no route.
//!
//! Pattern: Example-based rows over fakes of the ports.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;
mod windows_support;

use compose_support::{RECORDS, TASKS, read, task_form};
use fs_core_engine_contract::{Gesture, Point, RawInput};
use fs_engine_compositor::windows::{CompositorLimits, InputOutcome};
use fs_engine_compositor_contract::Engine;
use fs_engine_compositor_sources::{Admitted, FormData, ModuleName, Need};
use windows_support::{
    Fakes, fakes_described, frontend, other_frontend, person, request, target_of,
};

fn tasks_frontend() -> fs_engine_compositor_contract::FrontendRef {
    frontend()
}

fn setup() -> Fakes {
    let fake = fakes_described(
        CompositorLimits::standard(),
        vec![
            (tasks_frontend(), read(TASKS)),
            (other_frontend(), windows_support::description()),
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

fn press_item() -> RawInput {
    press(10, 60)
}

fn ai() -> fs_engine_compositor::windows::Actor {
    use fs_engine_compositor::windows::{Actor, ActorKind, ActorName};
    Actor::new(ActorKind::Ai, ActorName::parse("assistant").unwrap())
}

fn last_mark(fake: &Fakes) -> Option<fs_core_engine_contract::AiMark> {
    fake.engine.drawn().last().unwrap().trusted.ai_mark()
}

#[test]
fn an_ai_press_in_a_starter_drawn_window_redraws_it_with_the_mark_before_the_hand_off() {
    use fs_core_engine_contract::AiMark;
    let fake = setup();
    let anna = person(1);
    let starter = fake.compositor.as_subject(anna.clone());
    let window = starter.open(request(&anna)).unwrap();
    assert_eq!(last_mark(&fake), Some(AiMark::Absent));
    let drawn_before = fake.engine.drawn().len();
    let ai = fake.compositor.as_delegated(anna, ai());
    ai.input(window, press_item()).unwrap();
    assert_eq!(
        fake.engine.drawn().len(),
        drawn_before + 2,
        "drawn again first with the mark, and once more because the pressed item is now selected"
    );
    assert_eq!(last_mark(&fake), Some(AiMark::Present));
    let handed = fake.sink.handed();
    assert_eq!(handed.len(), 1);
    assert_eq!(
        handed[0].actor.kind(),
        fs_engine_compositor::windows::ActorKind::Ai
    );
    // A second AI word does not draw again: the mark is already there and the item is already selected.
    ai.input(window, press_item()).unwrap();
    assert_eq!(fake.engine.drawn().len(), drawn_before + 2);
}

#[test]
fn a_starter_raise_after_an_ai_action_keeps_the_mark_and_a_reopened_window_starts_unmarked() {
    use fs_core_engine_contract::AiMark;
    let fake = setup();
    let anna = person(1);
    let starter = fake.compositor.as_subject(anna.clone());
    let window = starter.open(request(&anna)).unwrap();
    fake.compositor
        .as_delegated(anna.clone(), ai())
        .input(window, press_item())
        .unwrap();
    starter.raise(window).unwrap();
    assert_eq!(
        last_mark(&fake),
        Some(AiMark::Present),
        "the starter does not wipe the mark"
    );
    starter
        .open_target(Some(window), target_of(other_frontend()))
        .unwrap();
    assert_eq!(
        last_mark(&fake),
        Some(AiMark::Present),
        "nor does navigation"
    );
    starter.close(window).unwrap();
    starter.open(request(&anna)).unwrap();
    assert_eq!(last_mark(&fake), Some(AiMark::Absent));
}

#[test]
fn a_window_opened_by_an_ai_is_marked_from_the_start_and_stays_marked_for_the_starter() {
    use fs_core_engine_contract::AiMark;
    let fake = setup();
    let anna = person(1);
    let window = fake
        .compositor
        .as_delegated(anna.clone(), ai())
        .open(request(&anna))
        .unwrap();
    assert_eq!(last_mark(&fake), Some(AiMark::Present));
    fake.compositor.as_subject(anna).raise(window).unwrap();
    assert_eq!(last_mark(&fake), Some(AiMark::Present));
}

#[test]
fn an_item_without_a_record_id_hands_nothing() {
    let fake = fakes_described(
        CompositorLimits::standard(),
        vec![(tasks_frontend(), read(TASKS))],
    );
    fake.link.admit_everywhere(
        Admitted {
            module: ModuleName::parse("tasks").unwrap(),
            need: Need::at_least(1),
        },
        1,
        vec![FormData {
            form: task_form(),
            pages: vec![b"[[record]]\ntitle = \"No id\"\n".to_vec()],
        }],
    );
    let anna = person(1);
    let a = fake.compositor.as_subject(anna.clone());
    let window = a.open(request(&anna)).unwrap();
    assert_eq!(
        a.input(window, press(10, 30)).unwrap(),
        InputOutcome::Ignored
    );
    assert_eq!(
        fake.sink.handed(),
        [] as [fs_engine_compositor_kit::HandedOff; 0]
    );
}

#[test]
fn an_ai_word_in_the_middle_of_a_starter_raise_never_loses_the_mark() {
    use fs_core_engine_contract::AiMark;
    let fake = setup();
    let anna = person(1);
    let starter = fake.compositor.as_subject(anna.clone());
    let window = starter.open(request(&anna)).unwrap();
    // While the starter's raise draws the window (unmarked: it read `marked = false`), an AI presses in the same window.
    let intruder = fake.compositor.as_delegated(anna, ai());
    fake.draw.before_next_draw(move || {
        intruder.input(window, press_item()).unwrap();
    });
    starter.raise(window).unwrap();
    assert_eq!(
        last_mark(&fake),
        Some(AiMark::Present),
        "the last drawn scene carries the mark"
    );
    assert_eq!(fake.sink.handed().len(), 1);
    // And it stays: the next starter word still draws it marked.
    starter.raise(window).unwrap();
    assert_eq!(last_mark(&fake), Some(AiMark::Present));
}

#[test]
fn a_word_reads_with_the_caller_of_that_word() {
    let fake = setup();
    let anna = person(1);
    let starter = fake.compositor.as_subject(anna.clone());
    let window = starter.open(request(&anna)).unwrap();
    let intruder = fake.compositor.as_delegated(anna, ai());
    intruder.input(window, press_item()).unwrap();
    // the window was opened by the starter; the word of the AI is read with the caller of the AI, never the starter's
    let actors: Vec<String> = fake
        .link
        .callers()
        .into_iter()
        .map(|caller| caller.actor.0)
        .collect();
    assert_eq!(actors.first().map(String::as_str), Some("starter:starter"));
    assert_eq!(actors.last().map(String::as_str), Some("ai:assistant"));
}
