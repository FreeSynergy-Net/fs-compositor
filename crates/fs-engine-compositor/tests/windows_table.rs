//! Rows of the table as a whole: many programs in ONE compositor, no reach across subjects, the door asked on every open and restore,
//! the bound on subject rings and the drop of a quiet ring (with the manual clock).
//!
//! Pattern: Example-based rows over fakes of the ports.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod windows_support;

use fs_engine_compositor::windows::CompositorLimits;
use fs_engine_compositor_contract::{Engine, EngineCode, EventCursor};
use windows_support::{
    code, fakes, fakes_with, frontend, other_frontend, person, request, target_of,
};

#[test]
fn two_programs_open_in_the_same_compositor_and_both_are_listed() {
    let fake = fakes();
    let (anna, ben) = (person(1), person(2));
    let a = fake.compositor.as_subject(anna.clone());
    let first = a.open(request(&anna)).unwrap();
    let second = a.open_target(None, target_of(other_frontend())).unwrap();
    assert_ne!(
        first, second,
        "a window ref only navigates; none opens a NEW window"
    );
    let listed = a.status().windows;
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0].frontend, frontend());
    assert_eq!(listed[1].frontend, other_frontend());
    // A second subject of the same compositor sees neither, and cannot touch them.
    let b = fake.compositor.as_subject(ben);
    assert_eq!(
        b.status().windows,
        [] as [fs_engine_compositor_contract::WindowStatus; 0]
    );
    assert_eq!(code(b.close(first)), EngineCode::WindowUnknown);
    assert_eq!(code(b.raise(second)), EngineCode::WindowUnknown);
    assert_eq!(
        b.events(EventCursor::first()).unwrap().events,
        [] as [fs_engine_compositor_contract::EngineEvent; 0]
    );
}

#[test]
fn raise_brings_a_window_to_the_front() {
    let fake = fakes();
    let anna = person(1);
    let a = fake.compositor.as_subject(anna.clone());
    let first = a.open(request(&anna)).unwrap();
    let second = a.open(request(&anna)).unwrap();
    let order = |view: &dyn Engine| {
        view.status()
            .windows
            .iter()
            .map(|w| w.window)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        order(&a),
        [first, second],
        "back to front: the newest window is in front"
    );
    a.raise(first).unwrap();
    assert_eq!(order(&a), [second, first]);
}

#[test]
fn navigation_does_not_change_the_stacking_order() {
    let fake = fakes();
    let anna = person(1);
    let a = fake.compositor.as_subject(anna.clone());
    let first = a.open(request(&anna)).unwrap();
    let second = a.open(request(&anna)).unwrap();
    let order = || {
        a.status()
            .windows
            .iter()
            .map(|w| w.window)
            .collect::<Vec<_>>()
    };
    assert_eq!(order(), [first, second]);
    // a word that only stores a new picture of the BACK window leaves it in the back
    a.open_target(Some(first), target_of(other_frontend()))
        .unwrap();
    assert_eq!(order(), [first, second]);
}

#[test]
fn window_ids_are_never_reused() {
    let fake = fakes();
    let anna = person(1);
    let a = fake.compositor.as_subject(anna.clone());
    let first = a.open(request(&anna)).unwrap();
    a.close(first).unwrap();
    assert_ne!(a.open(request(&anna)).unwrap(), first);
}

#[test]
fn the_door_is_asked_on_every_open_and_every_restore() {
    let fake = fakes();
    let anna = person(1);
    let a = fake.compositor.as_subject(anna.clone());
    assert_eq!(fake.door.asked(), 0);
    let window = a.open(request(&anna)).unwrap();
    assert_eq!(fake.door.asked(), 1, "open");
    a.open_target(None, target_of(frontend())).unwrap();
    assert_eq!(
        fake.door.asked(),
        2,
        "open_target without a window is an open"
    );
    let state = a.close(window).unwrap().state;
    a.open(request(&anna).restoring(state)).unwrap();
    assert_eq!(
        fake.door.asked(),
        3,
        "restore: a state of yesterday is no right today"
    );
}

#[test]
fn a_denied_open_or_restore_refuses_and_changes_nothing() {
    let fake = fakes();
    let anna = person(1);
    let a = fake.compositor.as_subject(anna.clone());
    let window = a.open(request(&anna)).unwrap();
    let state = a.close(window).unwrap().state;
    fake.door.deny(anna.clone());
    assert_eq!(
        code(a.open(request(&anna).restoring(state))),
        EngineCode::RestoreRefused
    );
    assert_eq!(
        code(a.open(request(&anna))),
        EngineCode::RestoreRefused,
        "the door's own refusal passes through on a fresh open"
    );
    assert_eq!(
        code(a.open_target(None, target_of(frontend()))),
        EngineCode::RestoreRefused
    );
    assert_eq!(
        a.status().windows,
        [] as [fs_engine_compositor_contract::WindowStatus; 0]
    );
    assert_eq!(
        a.events(EventCursor::first()).unwrap().events.len(),
        2,
        "only the first open and its close"
    );
    fake.door.allow_all();
    assert!(a.open(request(&anna)).is_ok());
}

#[test]
fn the_door_is_asked_again_when_a_window_navigates_and_may_refuse() {
    let fake = fakes();
    let anna = person(1);
    let a = fake.compositor.as_subject(anna.clone());
    let window = a.open(request(&anna)).unwrap();
    fake.door.deny(anna);
    assert!(
        a.open_target(Some(window), target_of(other_frontend()))
            .is_err()
    );
    assert_eq!(
        a.status().windows[0].frontend,
        frontend(),
        "a refused navigation changes nothing"
    );
}

#[test]
fn a_restored_state_above_the_ceiling_of_the_table_is_refused() {
    let wide = fakes();
    let anna = person(1);
    let a = wide.compositor.as_subject(anna.clone());
    let window = a.open(request(&anna)).unwrap();
    let state = a.close(window).unwrap().state;
    let narrow = fakes_with(
        CompositorLimits::standard()
            .with_ceiling(fs_engine_compositor_contract::SizeCeiling::new(100).unwrap()),
    );
    let b = narrow.compositor.as_subject(anna.clone());
    assert_eq!(
        code(b.open(request(&anna).restoring(state))),
        EngineCode::SizeTooLarge
    );
}
