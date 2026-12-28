//! Rows of the rings of subjects: the drop of a quiet ring without windows (with the manual clock) and the bound on the number of
//! subjects whose rings are kept.
//!
//! Pattern: Example-based rows over fakes of the ports.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod windows_support;

use std::time::Duration;

use fs_engine_compositor::windows::CompositorLimits;
use fs_engine_compositor_contract::{Engine, EngineCode, EngineEvent, EventCursor};
use windows_support::{code, fakes, fakes_with, person, request};

#[test]
fn the_ring_of_a_quiet_subject_without_windows_is_dropped() {
    let limits = CompositorLimits::standard().with_quiet_time(Duration::from_secs(60));
    let fake = fakes_with(limits);
    let (anna, ben) = (person(1), person(2));
    let (a, b) = (
        fake.compositor.as_subject(anna.clone()),
        fake.compositor.as_subject(ben.clone()),
    );
    let window = a.open(request(&anna)).unwrap();
    let seen = a.events(EventCursor::first()).unwrap().next;
    a.close(window).unwrap();
    b.open(request(&ben)).unwrap();
    assert_eq!(fake.compositor.ring_count(), 2);
    fake.clock.advance(Duration::from_secs(59));
    b.status();
    assert_eq!(fake.compositor.ring_count(), 2, "not quiet long enough");
    fake.clock.advance(Duration::from_secs(1));
    b.status();
    assert_eq!(
        fake.compositor.ring_count(),
        1,
        "a's ring is gone: no window and quiet"
    );
    // The cursor of the dropped ring is not one this table gave any more.
    assert_eq!(code(a.events(seen.after(1))), EngineCode::EventCursorBad);
}

#[test]
fn a_subject_with_an_open_window_keeps_its_ring_however_quiet() {
    let limits = CompositorLimits::standard().with_quiet_time(Duration::from_secs(60));
    let fake = fakes_with(limits);
    let (anna, ben) = (person(1), person(2));
    let (a, b) = (
        fake.compositor.as_subject(anna.clone()),
        fake.compositor.as_subject(ben.clone()),
    );
    a.open(request(&anna)).unwrap();
    b.open(request(&ben)).unwrap();
    fake.clock.advance(Duration::from_secs(3600));
    b.status();
    assert_eq!(fake.compositor.ring_count(), 2);
    assert_eq!(a.events(EventCursor::first()).unwrap().events.len(), 1);
}

#[test]
fn a_subject_that_polls_keeps_its_own_ring_alive() {
    let limits = CompositorLimits::standard().with_quiet_time(Duration::from_secs(60));
    let fake = fakes_with(limits);
    let (anna, ben) = (person(1), person(2));
    let (a, b) = (
        fake.compositor.as_subject(anna.clone()),
        fake.compositor.as_subject(ben.clone()),
    );
    let window = a.open(request(&anna)).unwrap();
    a.close(window).unwrap();
    for _ in 0..3 {
        fake.clock.advance(Duration::from_secs(40));
        a.events(EventCursor::first()).unwrap();
        b.status();
    }
    assert_eq!(
        fake.compositor.ring_count(),
        1,
        "a polled every 40 s, so it was never quiet for 60 s"
    );
    assert_eq!(a.events(EventCursor::first()).unwrap().events.len(), 2);
}

#[test]
fn the_number_of_subject_rings_is_bounded() {
    let limits = CompositorLimits::standard()
        .with_subjects(2)
        .with_quiet_time(Duration::from_secs(60));
    let fake = fakes_with(limits);
    let views: Vec<_> = (1..=3)
        .map(|n| (person(n), fake.compositor.as_subject(person(n))))
        .collect();
    views[0].1.open(request(&views[0].0)).unwrap();
    views[1].1.open(request(&views[1].0)).unwrap();
    assert_eq!(
        code(views[2].1.open(request(&views[2].0))),
        EngineCode::NotReady,
        "no room: both others have windows"
    );
    assert!(
        views[2].1.status().windows.is_empty(),
        "a refused word changes nothing"
    );
    // The first subject closes its window and is quiet: the room is free again.
    let first = views[0].1.status().windows[0].window;
    views[0].1.close(first).unwrap();
    fake.clock.advance(Duration::from_secs(61));
    assert!(views[2].1.open(request(&views[2].0)).is_ok());
    assert_eq!(fake.compositor.ring_count(), 2);
}

#[test]
fn the_limits_are_clamped_to_the_ceilings_of_the_code() {
    use fs_engine_compositor::windows::{
        QUIET_TIME_CODE_FLOOR, RING_CODE_CEILING, SUBJECTS_CODE_CEILING,
    };
    let limits = CompositorLimits::standard()
        .with_ring(usize::MAX)
        .with_subjects(usize::MAX)
        .with_quiet_time(Duration::ZERO);
    assert_eq!(limits.ring_size(), RING_CODE_CEILING);
    assert_eq!(limits.subjects(), SUBJECTS_CODE_CEILING);
    assert_eq!(limits.quiet_time(), QUIET_TIME_CODE_FLOOR);
    assert_eq!(
        CompositorLimits::standard().with_ring(0).ring_size(),
        fs_engine_compositor_contract::EVENT_RING_MINIMUM
    );
    assert_eq!(CompositorLimits::standard().with_subjects(0).subjects(), 1);
}

#[test]
fn a_burst_of_subject_b_never_causes_a_gap_for_a_even_with_the_clock_moving() {
    let fake = fakes();
    let (anna, ben) = (person(1), person(2));
    let (a, b) = (
        fake.compositor.as_subject(anna.clone()),
        fake.compositor.as_subject(ben.clone()),
    );
    let window = a.open(request(&anna)).unwrap();
    for _ in 0..300 {
        fake.clock.advance(Duration::from_millis(10));
        let w = b.open(request(&ben)).unwrap();
        b.close(w).unwrap();
    }
    let batch = a.events(EventCursor::first()).unwrap();
    assert!(
        matches!(batch.events.as_slice(), [EngineEvent::WindowOpened { window: w, .. }] if *w == window)
    );
}
