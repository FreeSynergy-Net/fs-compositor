//! Rows of the fake engine: one per rule of the contract it keeps (delegated stamp, subject reach, window-unknown, event ring,
//! data of a restored state, size ceiling, close answer).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_value::{PartyKind, PersonRef, Reference};
use fs_engine_compositor_contract::{
    ActorRef, Engine, EngineCode, EngineEvent, EngineReadiness, EventCursor, FrontendRef, LookRef,
    OpenWindow, Size, SizeCeiling, StartView, Target, WindowData, WindowExit,
};
use fs_engine_compositor_kit::{FAKE_PICTURE_BYTES, FakeEngine};

fn reference(text: &str) -> Reference {
    Reference::parse(text).expect("a valid reference")
}

fn person(last: u8) -> PersonRef {
    PersonRef {
        id: reference(&format!(
            "urn:uuid:0190a000-0000-7000-8000-0000000000{last:02}"
        )),
        kind: PartyKind::Person,
        frozen_copy: None,
    }
}

fn frontend() -> FrontendRef {
    FrontendRef(reference("urn:fs:frontend:calendar:1"))
}

fn request(who: &PersonRef) -> OpenWindow {
    OpenWindow::new(frontend(), ActorRef(who.clone()))
}

fn target() -> Target {
    let mut target = Target::of_kind(reference("urn:fs:kind:task"));
    target.frontend = Some(frontend());
    target
}

fn code<T: std::fmt::Debug>(
    result: Result<T, fs_engine_compositor_contract::EngineRefusal>,
) -> EngineCode {
    result.unwrap_err().code()
}

#[test]
fn open_needs_the_delegated_stamp_of_the_same_subject() {
    let engine = FakeEngine::new();
    let (anna, ben) = (person(1), person(2));
    assert_eq!(
        code(engine.as_plain_starter().open(request(&anna))),
        EngineCode::DelegationRequired
    );
    assert_eq!(
        code(engine.as_subject(ben).open(request(&anna))),
        EngineCode::ActorMismatch
    );
    assert!(engine.as_subject(anna.clone()).open(request(&anna)).is_ok());
}

#[test]
fn status_and_events_show_only_the_windows_of_the_subject() {
    let engine = FakeEngine::new();
    let (anna, ben) = (person(1), person(2));
    let (a, b) = (
        engine.as_subject(anna.clone()),
        engine.as_subject(ben.clone()),
    );
    a.open(request(&anna)).unwrap();
    b.open(request(&ben)).unwrap();
    let status = a.status();
    assert_eq!(status.readiness, EngineReadiness::Ready);
    assert_eq!(status.windows.len(), 1);
    assert_eq!(status.windows[0].actor, ActorRef(anna));
    assert_eq!(a.events(EventCursor::first()).unwrap().events.len(), 1);
    assert_eq!(
        engine.as_plain_starter().status().windows,
        [] as [fs_engine_compositor_contract::WindowStatus; 0]
    );
}

#[test]
fn another_subjects_window_is_window_unknown_never_actor_mismatch() {
    let engine = FakeEngine::new();
    let (anna, ben) = (person(1), person(2));
    let window = engine
        .as_subject(anna.clone())
        .open(request(&anna))
        .unwrap();
    let b = engine.as_subject(ben);
    assert_eq!(code(b.raise(window)), EngineCode::WindowUnknown);
    assert_eq!(code(b.close(window)), EngineCode::WindowUnknown);
    assert_eq!(
        code(b.open_target(Some(window), target())),
        EngineCode::WindowUnknown
    );
    let missing = engine
        .as_subject(anna)
        .close(window)
        .map(|_| ())
        .and_then(|()| b.raise(window));
    assert_eq!(code(missing), EngineCode::WindowUnknown);
}

#[test]
fn close_answers_the_state_and_an_ok_exit() {
    let engine = FakeEngine::new();
    let anna = person(1);
    let a = engine.as_subject(anna.clone());
    let window = a
        .open(request(&anna).with_start_view(StartView {
            form: reference("urn:fs:form:me:1"),
            record: None,
        }))
        .unwrap();
    let closed = a.close(window).unwrap();
    assert_eq!(closed.exit, WindowExit::Ok);
    assert_eq!(closed.state.target.kind, reference("urn:fs:form:me:1"));
    assert_eq!(
        a.status().windows,
        [] as [fs_engine_compositor_contract::WindowStatus; 0]
    );
    assert!(a.raise(window).is_err());
}

#[test]
fn open_target_opens_a_new_window_or_moves_an_own_one() {
    let engine = FakeEngine::new();
    let anna = person(1);
    let a = engine.as_subject(anna.clone());
    let fresh = a.open_target(None, target()).unwrap();
    assert_eq!(a.status().windows.len(), 1);
    assert_eq!(a.open_target(Some(fresh), target()).unwrap(), fresh);
    assert_eq!(
        code(a.open_target(None, Target::of_kind(reference("urn:fs:kind:task")))),
        EngineCode::TargetUnknown
    );
}

#[test]
fn render_answers_a_tiny_picture_and_refuses_above_the_ceiling() {
    let engine = FakeEngine::new().with_ceiling(SizeCeiling::new(100).unwrap());
    let anna = person(1);
    let a = engine.as_subject(anna);
    let look = LookRef(reference("urn:fs:look:default"));
    let wide = SizeCeiling::new(200).unwrap();
    let small = Size::new(50, 50, wide).unwrap();
    let picture = a.render(target(), small, look.clone()).unwrap();
    assert_eq!(picture.bytes, FAKE_PICTURE_BYTES);
    assert_eq!(picture.size, small);
    let big = Size::new(150, 50, wide).unwrap();
    assert_eq!(
        code(a.render(target(), big, look.clone())),
        EngineCode::SizeTooLarge
    );
    assert_eq!(
        code(engine.as_plain_starter().render(target(), small, look)),
        EngineCode::DelegationRequired
    );
}

#[test]
fn the_event_ring_is_bounded_and_an_old_cursor_is_an_event_gap() {
    let engine = FakeEngine::new();
    let anna = person(1);
    let a = engine.as_subject(anna.clone());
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
fn the_close_event_carries_the_exit() {
    let engine = FakeEngine::new();
    let anna = person(1);
    let a = engine.as_subject(anna.clone());
    let window = a.open(request(&anna)).unwrap();
    a.close(window).unwrap();
    let seen = a.events(EventCursor::first()).unwrap().events;
    assert!(matches!(
        seen.last(),
        Some(EngineEvent::WindowClosed {
            exit: WindowExit::Ok,
            ..
        })
    ));
}

#[test]
fn a_sample_window_stays_sample_through_close_and_restore() {
    let engine = FakeEngine::new();
    let anna = person(1);
    let a = engine.as_subject(anna.clone());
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
fn polling_from_next_gets_only_new_events() {
    let engine = FakeEngine::new();
    let (anna, ben) = (person(1), person(2));
    let (a, b) = (
        engine.as_subject(anna.clone()),
        engine.as_subject(ben.clone()),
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
    let engine = FakeEngine::new();
    let (anna, ben) = (person(1), person(2));
    let (a, b) = (
        engine.as_subject(anna.clone()),
        engine.as_subject(ben.clone()),
    );
    a.open(request(&anna)).unwrap();
    for _ in 0..500 {
        b.open(request(&ben)).unwrap();
    }
    let batch = a.events(EventCursor::first()).unwrap();
    assert_eq!(batch.events.len(), 1, "the own event is still there");
    assert_eq!(
        code(b.events(EventCursor::first())),
        EngineCode::EventGap,
        "the burst evicts only the burster's own events"
    );
}

#[test]
fn the_next_cursor_does_not_move_when_only_another_subject_acts() {
    let engine = FakeEngine::new();
    let (anna, ben) = (person(1), person(2));
    let (a, b) = (
        engine.as_subject(anna.clone()),
        engine.as_subject(ben.clone()),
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
