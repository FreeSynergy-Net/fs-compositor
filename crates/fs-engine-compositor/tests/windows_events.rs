//! Rows of the events and of restore on the real window table: the bounded ring per subject, `event-gap`, polling from `next`, the
//! burst of another subject, and the data and start view of a restored state.
//!
//! Pattern: Conformance rows against the port `Engine`.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod windows_support;

use fs_engine_compositor::windows::CompositorLimits;
use fs_engine_compositor_contract::{
    Engine, EngineCode, EngineEvent, EventCursor, StartView, WindowData, WindowExit,
};
use windows_support::{code, fakes, fakes_with, person, reference, request, target};

#[test]
fn the_event_ring_is_bounded_and_an_old_cursor_is_an_event_gap() {
    let table = fakes_with(CompositorLimits::standard().with_windows(100)).compositor;
    let anna = person(1);
    let a = table.as_subject(anna.clone());
    for _ in 0..70 {
        a.open(request(&anna)).unwrap();
    }
    assert_eq!(code(a.events(EventCursor::first())), EngineCode::EventGap);
    // 70 events in a ring of 64: the oldest kept is number 6.
    let now = a.events(EventCursor::at(6)).unwrap().next;
    assert_eq!(now, EventCursor::at(70));
    assert_eq!(
        a.events(now).unwrap().events,
        [] as [fs_engine_compositor_contract::EngineEvent; 0]
    );
    assert_eq!(code(a.events(now.after(1))), EngineCode::EventCursorBad);
    a.raise(a.status().windows[0].window).unwrap();
    let window = a.open(request(&anna)).unwrap();
    let seen = a.events(now).unwrap().events;
    assert!(
        matches!(seen.as_slice(), [EngineEvent::WindowOpened { window: w, .. }] if *w == window)
    );
}

#[test]
fn the_close_event_carries_the_exit_and_navigation_a_moved_event() {
    let table = fakes().compositor;
    let anna = person(1);
    let a = table.as_subject(anna.clone());
    let window = a.open(request(&anna)).unwrap();
    a.open_target(Some(window), target()).unwrap();
    a.close(window).unwrap();
    let seen = a.events(EventCursor::first()).unwrap().events;
    assert!(matches!(seen[1], EngineEvent::WindowMoved { .. }));
    assert!(matches!(
        seen[2],
        EngineEvent::WindowClosed {
            exit: WindowExit::Ok,
            ..
        }
    ));
}

#[test]
fn a_sample_window_stays_sample_through_close_and_restore() {
    let table = fakes().compositor;
    let anna = person(1);
    let a = table.as_subject(anna.clone());
    let window = a
        .open(request(&anna).with_data(WindowData::Sample))
        .unwrap();
    let state = a.close(window).unwrap().state;
    assert_eq!(state.data, WindowData::Sample);
    // K3: the request says Real, the saved state says Sample: the state wins.
    let back = a
        .open(request(&anna).with_data(WindowData::Real).restoring(state))
        .unwrap();
    assert_eq!(a.status().windows[0].window, back);
    assert_eq!(a.status().windows[0].state.data, WindowData::Sample);
}

#[test]
fn restore_wins_over_the_start_view() {
    let table = fakes().compositor;
    let anna = person(1);
    let a = table.as_subject(anna.clone());
    let first = a.open(request(&anna)).unwrap();
    let state = a.close(first).unwrap().state;
    let view = StartView {
        form: reference("urn:fs:form:me:1"),
        record: None,
    };
    let back = a
        .open(
            request(&anna)
                .with_start_view(view.clone())
                .restoring(state.clone()),
        )
        .unwrap();
    assert_eq!(
        a.status().windows[0].state,
        state,
        "the saved state is shown, not the start view"
    );
    assert_eq!(a.start_view(back).unwrap(), None);
    let fresh = a
        .open(request(&anna).with_start_view(view.clone()))
        .unwrap();
    assert_eq!(a.start_view(fresh).unwrap(), Some(view));
    let ben = table.as_subject(person(2));
    assert_eq!(code(ben.start_view(fresh)), EngineCode::WindowUnknown);
}

#[test]
fn polling_from_next_gets_only_new_events() {
    let table = fakes().compositor;
    let (anna, ben) = (person(1), person(2));
    let (a, b) = (
        table.as_subject(anna.clone()),
        table.as_subject(ben.clone()),
    );
    let window = a.open(request(&anna)).unwrap();
    b.open(request(&ben)).unwrap();
    let first = a.events(EventCursor::first()).unwrap();
    assert_eq!(first.events.len(), 1);
    assert_eq!(
        first.next,
        EventCursor::at(1),
        "the cursor counts only the own events"
    );
    b.open(request(&ben)).unwrap();
    a.close(window).unwrap();
    let second = a.events(first.next).unwrap();
    assert!(matches!(
        second.events.as_slice(),
        [EngineEvent::WindowClosed { .. }]
    ));
    assert_eq!(second.next, EventCursor::at(2));
    assert_eq!(
        a.events(second.next).unwrap().events,
        [] as [fs_engine_compositor_contract::EngineEvent; 0]
    );
}

#[test]
fn a_burst_of_another_subject_never_causes_a_gap() {
    let table = fakes_with(CompositorLimits::standard().with_windows(600)).compositor;
    let (anna, ben) = (person(1), person(2));
    let (a, b) = (
        table.as_subject(anna.clone()),
        table.as_subject(ben.clone()),
    );
    a.open(request(&anna)).unwrap();
    for _ in 0..500 {
        b.open(request(&ben)).unwrap();
    }
    assert_eq!(
        a.events(EventCursor::first()).unwrap().events.len(),
        1,
        "the own event is still there"
    );
    assert_eq!(
        code(b.events(EventCursor::first())),
        EngineCode::EventGap,
        "the burst evicts only the burster's own events"
    );
}

#[test]
fn the_next_cursor_does_not_move_when_only_another_subject_acts() {
    let table = fakes().compositor;
    let (anna, ben) = (person(1), person(2));
    let (a, b) = (
        table.as_subject(anna.clone()),
        table.as_subject(ben.clone()),
    );
    a.open(request(&anna)).unwrap();
    let before = a.events(EventCursor::first()).unwrap().next;
    b.open(request(&ben)).unwrap();
    b.open(request(&ben)).unwrap();
    let after = a.events(before).unwrap();
    assert_eq!(after.next, before);
    assert_eq!(
        after.events,
        [] as [fs_engine_compositor_contract::EngineEvent; 0]
    );
}
