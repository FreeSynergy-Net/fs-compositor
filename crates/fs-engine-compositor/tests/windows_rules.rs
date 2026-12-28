//! Rows of the real window table, one per rule of the contract docs and per row of the kit's `FakeEngine` (ported, then extended):
//! delegated stamp, subject reach, `window-unknown`, event ring and gap, data of a restored state, size ceiling, close answer.
//!
//! Pattern: Conformance rows against the port `Engine`.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod windows_support;

use fs_engine_compositor::windows::CompositorLimits;
use fs_engine_compositor_contract::{
    ActorRef, Engine, EngineCode, EngineReadiness, EventCursor, LookRef, Size, SizeCeiling,
    StartView, WindowExit,
};
use fs_engine_compositor_kit::FAKE_PICTURE_BYTES;
use windows_support::{
    code, fakes, fakes_with, other_frontend, person, reference, request, target, target_of,
    unknown_frontend,
};

#[test]
fn open_needs_the_delegated_stamp_of_the_same_subject() {
    let table = fakes().compositor;
    let (anna, ben) = (person(1), person(2));
    assert_eq!(
        code(table.as_plain_starter().open(request(&anna))),
        EngineCode::DelegationRequired
    );
    assert_eq!(
        code(table.as_subject(ben).open(request(&anna))),
        EngineCode::ActorMismatch
    );
    assert!(table.as_subject(anna.clone()).open(request(&anna)).is_ok());
}

#[test]
fn status_and_events_show_only_the_windows_of_the_subject() {
    let table = fakes().compositor;
    let (anna, ben) = (person(1), person(2));
    let (a, b) = (
        table.as_subject(anna.clone()),
        table.as_subject(ben.clone()),
    );
    a.open(request(&anna)).unwrap();
    b.open(request(&ben)).unwrap();
    let status = a.status();
    assert_eq!(status.readiness, EngineReadiness::Ready);
    assert_eq!(status.windows.len(), 1);
    assert_eq!(status.windows[0].actor, ActorRef(anna));
    assert_eq!(a.events(EventCursor::first()).unwrap().events.len(), 1);
    assert_eq!(
        table.as_plain_starter().status().windows,
        [] as [fs_engine_compositor_contract::WindowStatus; 0]
    );
    assert_eq!(
        code(table.as_plain_starter().events(EventCursor::first())),
        EngineCode::DelegationRequired
    );
}

#[test]
fn another_subjects_window_is_window_unknown_never_actor_mismatch() {
    let table = fakes().compositor;
    let (anna, ben) = (person(1), person(2));
    let window = table.as_subject(anna.clone()).open(request(&anna)).unwrap();
    let b = table.as_subject(ben);
    assert_eq!(code(b.raise(window)), EngineCode::WindowUnknown);
    assert_eq!(code(b.close(window)), EngineCode::WindowUnknown);
    assert_eq!(
        code(b.open_target(Some(window), target())),
        EngineCode::WindowUnknown
    );
    // Even a target that would be refused otherwise: the window is looked up first, so nothing leaks.
    assert_eq!(
        code(b.open_target(Some(window), target_of(unknown_frontend()))),
        EngineCode::WindowUnknown
    );
    let missing = table
        .as_subject(anna)
        .close(window)
        .map(|_| ())
        .and_then(|()| b.raise(window));
    assert_eq!(code(missing), EngineCode::WindowUnknown);
}

#[test]
fn close_answers_the_state_and_an_ok_exit() {
    let table = fakes().compositor;
    let anna = person(1);
    let a = table.as_subject(anna.clone());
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
    let table = fakes().compositor;
    let anna = person(1);
    let a = table.as_subject(anna);
    let fresh = a.open_target(None, target()).unwrap();
    assert_eq!(a.status().windows.len(), 1);
    assert_eq!(a.open_target(Some(fresh), target()).unwrap(), fresh);
    assert_eq!(
        a.status().windows.len(),
        1,
        "a window ref navigates, it opens no second window"
    );
    assert_eq!(
        code(a.open_target(None, fplain())),
        EngineCode::TargetUnknown
    );
    assert_eq!(
        code(table.as_plain_starter().open_target(None, target())),
        EngineCode::DelegationRequired
    );
}

fn fplain() -> fs_engine_compositor_contract::Target {
    fs_engine_compositor_contract::Target::of_kind(reference("urn:fs:kind:task"))
}

#[test]
fn navigating_to_another_frontend_changes_the_frontend_of_the_window() {
    let table = fakes().compositor;
    let a = table.as_subject(person(1));
    let window = a.open_target(None, target()).unwrap();
    a.open_target(Some(window), target_of(other_frontend()))
        .unwrap();
    let shown = &a.status().windows[0];
    assert_eq!(shown.frontend, other_frontend());
    assert_eq!(shown.state.scope.0, other_frontend().0);
}

#[test]
fn an_unknown_frontend_is_refused_everywhere_and_changes_nothing() {
    let table = fakes().compositor;
    let anna = person(1);
    let a = table.as_subject(anna.clone());
    let open = request(&anna);
    let nowhere =
        fs_engine_compositor_contract::OpenWindow::new(unknown_frontend(), open.actor().clone());
    assert_eq!(code(a.open(nowhere)), EngineCode::FrontendUnknown);
    assert_eq!(
        code(a.open_target(None, target_of(unknown_frontend()))),
        EngineCode::FrontendUnknown
    );
    let window = a.open(open).unwrap();
    let before = a.status();
    assert_eq!(
        code(a.open_target(Some(window), target_of(unknown_frontend()))),
        EngineCode::FrontendUnknown
    );
    assert_eq!(a.status(), before, "a refused word changes nothing");
    assert_eq!(
        a.events(EventCursor::first()).unwrap().events.len(),
        1,
        "and publishes nothing"
    );
}

#[test]
fn render_answers_a_picture_and_refuses_above_the_ceiling() {
    let limits = CompositorLimits::standard().with_ceiling(SizeCeiling::new(100).unwrap());
    let table = fakes_with(limits).compositor;
    let a = table.as_subject(person(1));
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
        code(table.as_plain_starter().render(target(), small, look)),
        EngineCode::DelegationRequired
    );
}

#[test]
fn a_fresh_window_asks_for_a_size_above_the_ceiling_and_is_refused_and_the_default_is_cut() {
    let limits = CompositorLimits::standard().with_ceiling(SizeCeiling::new(500).unwrap());
    let table = fakes_with(limits).compositor;
    let anna = person(1);
    let a = table.as_subject(anna.clone());
    let wide = SizeCeiling::new(900).unwrap();
    let placement = fs_engine_compositor_contract::Placement {
        position: None,
        size: Some(Size::new(700, 100, wide).unwrap()),
    };
    assert_eq!(
        code(a.open(request(&anna).placed(placement))),
        EngineCode::SizeTooLarge
    );
    let window = a.open(request(&anna)).unwrap();
    let state = &a.status().windows[0].state;
    assert_eq!(
        (state.size.width(), state.size.height()),
        (500, 500),
        "800x600 cut to the ceiling"
    );
    assert_eq!(a.status().windows[0].window, window);
}
