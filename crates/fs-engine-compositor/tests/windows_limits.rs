//! Rows of the two bounds of a subject's reach: the door asked before `render` (no actorless read path) and the bound on open windows
//! per subject (`too-many-windows`).
//!
//! Pattern: Example-based rows over fakes of the ports.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod windows_support;

use fs_engine_compositor::windows::{CompositorLimits, WINDOWS_CODE_CEILING};
use fs_engine_compositor_contract::{Engine, EngineCode, LookRef, Size, SizeCeiling};
use windows_support::{
    code, fakes, fakes_with, other_frontend, person, reference, request, target, target_of,
};

fn small() -> Size {
    Size::new(50, 50, SizeCeiling::new(100).unwrap()).unwrap()
}

fn look() -> LookRef {
    LookRef(reference("urn:fs:look:default"))
}

#[test]
fn a_refused_target_gives_no_picture_and_the_engine_is_never_called() {
    let fake = fakes();
    let anna = person(1);
    let a = fake.compositor.as_subject(anna.clone());
    fake.door.deny_read(anna);
    assert_eq!(
        code(a.render(target(), small(), look())),
        EngineCode::TargetUnknown,
        "the door's own refusal, as given"
    );
    assert_eq!(fake.door.reads_asked(), 1);
    assert_eq!(fake.draw.log().drawn.len(), 0);
}

#[test]
fn an_allowed_target_is_drawn_after_the_door_was_asked() {
    let fake = fakes();
    let a = fake.compositor.as_subject(person(1));
    assert!(a.render(target(), small(), look()).is_ok());
    assert_eq!(
        (fake.door.reads_asked(), fake.draw.log().drawn.len()),
        (1, 1)
    );
    // Another person's denial does not reach this subject.
    fake.door.deny_read(person(2));
    assert!(a.render(target(), small(), look()).is_ok());
}

#[test]
fn the_plain_starter_is_refused_before_the_door_is_asked() {
    let fake = fakes();
    let plain = fake.compositor.as_plain_starter();
    assert_eq!(
        code(plain.render(target(), small(), look())),
        EngineCode::DelegationRequired
    );
    assert_eq!(
        (fake.door.reads_asked(), fake.draw.log().drawn.len()),
        (0, 0)
    );
}

#[test]
fn the_bound_on_open_windows_refuses_and_closing_one_frees_a_slot() {
    let fake = fakes_with(CompositorLimits::standard().with_windows(2));
    let anna = person(1);
    let a = fake.compositor.as_subject(anna.clone());
    let first = a.open(request(&anna)).unwrap();
    a.open_target(None, target_of(other_frontend())).unwrap();
    assert_eq!(code(a.open(request(&anna))), EngineCode::TooManyWindows);
    assert_eq!(
        code(a.open_target(None, target())),
        EngineCode::TooManyWindows
    );
    let state = a.status().windows[0].state.clone();
    assert_eq!(
        code(a.open(request(&anna).restoring(state))),
        EngineCode::TooManyWindows
    );
    assert_eq!(
        a.status().windows.len(),
        2,
        "a refused word changes nothing"
    );
    // Navigating an open window is no new window.
    assert!(
        a.open_target(Some(first), target_of(other_frontend()))
            .is_ok()
    );
    a.close(first).unwrap();
    assert!(a.open(request(&anna)).is_ok());
}

#[test]
fn the_refusal_names_the_limit_and_another_subject_is_not_affected() {
    let fake = fakes_with(CompositorLimits::standard().with_windows(1));
    let (anna, ben) = (person(1), person(2));
    let (a, b) = (
        fake.compositor.as_subject(anna.clone()),
        fake.compositor.as_subject(ben.clone()),
    );
    a.open(request(&anna)).unwrap();
    let refusal = a.open(request(&anna)).unwrap_err();
    assert_eq!(refusal.code(), EngineCode::TooManyWindows);
    assert!(b.open(request(&ben)).is_ok(), "the bound is per subject");
}

#[test]
fn the_bound_is_clamped_to_its_ceiling() {
    assert_eq!(CompositorLimits::standard().windows(), 64);
    assert_eq!(
        CompositorLimits::standard()
            .with_windows(usize::MAX)
            .windows(),
        WINDOWS_CODE_CEILING
    );
    assert_eq!(CompositorLimits::standard().with_windows(0).windows(), 1);
    assert_eq!(WINDOWS_CODE_CEILING, 1024);
}
