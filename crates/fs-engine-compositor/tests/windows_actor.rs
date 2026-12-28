//! Rows of the delegated stamp as subject AND actor (the door judges the intersection of the two) and of the window ids (a sequence of
//! the subject's own, never shared with other subjects).
//!
//! Pattern: Example-based rows over fakes of the ports.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod windows_support;

use fs_engine_compositor::windows::{Actor, ActorKind, ActorName};
use fs_engine_compositor_contract::{Engine, LookRef, Size, SizeCeiling};
use windows_support::{code, fakes, person, reference, request, target};

fn assistant() -> Actor {
    Actor::new(ActorKind::Ai, ActorName::parse("assistant").unwrap())
}

fn small() -> Size {
    Size::new(50, 50, SizeCeiling::new(100).unwrap()).unwrap()
}

fn look() -> LookRef {
    LookRef(reference("urn:fs:look:default"))
}

#[test]
fn the_subject_may_but_the_actor_may_not_is_refused_and_nothing_is_drawn() {
    let fake = fakes();
    let anna = person(1);
    fake.door.deny_actor(ActorName::parse("assistant").unwrap());
    let ai = fake.compositor.as_delegated(anna.clone(), assistant());
    assert!(ai.open(request(&anna)).is_err());
    assert!(ai.render(target(), small(), look()).is_err());
    assert_eq!(fake.draw.log().drawn.len(), 0);
    assert_eq!(
        ai.status().windows,
        [] as [fs_engine_compositor_contract::WindowStatus; 0]
    );
    // The same subject through the ordinary starter is allowed: only the actor differs.
    assert!(
        fake.compositor
            .as_subject(anna.clone())
            .open(request(&anna))
            .is_ok()
    );
}

#[test]
fn the_actor_may_but_the_subject_may_not_is_refused() {
    let fake = fakes();
    let anna = person(1);
    fake.door.deny(anna.clone());
    fake.door.deny_read(anna.clone());
    let ai = fake.compositor.as_delegated(anna.clone(), assistant());
    assert!(ai.open(request(&anna)).is_err());
    assert!(ai.render(target(), small(), look()).is_err());
    assert_eq!(fake.draw.log().drawn.len(), 0);
}

#[test]
fn both_may_opens_and_renders() {
    let fake = fakes();
    let anna = person(1);
    let ai = fake.compositor.as_delegated(anna.clone(), assistant());
    assert!(ai.open(request(&anna)).is_ok());
    assert!(ai.render(target(), small(), look()).is_ok());
    assert_eq!(fake.draw.log().drawn.len(), 2);
}

fn sequence_of(window: fs_engine_compositor_contract::WindowRef) -> u64 {
    // the two top bits of the sequence field are the UUID variant
    u64::from_be_bytes(window.0.as_bytes()[8..].try_into().unwrap()) & !(0b11 << 62)
}

#[test]
fn a_subjects_ids_do_not_show_the_activity_of_other_subjects() {
    let fake = fakes();
    let (anna, ben) = (person(1), person(2));
    let (a, b) = (
        fake.compositor.as_subject(anna.clone()),
        fake.compositor.as_subject(ben.clone()),
    );
    let first = a.open(request(&anna)).unwrap();
    let others: Vec<_> = (0..5).map(|_| b.open(request(&ben)).unwrap()).collect();
    let second = a.open(request(&anna)).unwrap();
    assert_eq!(
        sequence_of(second),
        sequence_of(first) + 1,
        "ben's burst left no gap in anna's sequence"
    );
    assert_ne!(
        first.0.as_bytes()[..8],
        others[0].0.as_bytes()[..8],
        "the nonce differs per subject, so the ids stay unique in the table"
    );
    assert!(others.iter().all(|w| w != &first && w != &second));
}

#[test]
fn a_new_ring_after_a_drop_never_reuses_an_id() {
    use std::time::Duration;
    let fake = fakes();
    let (anna, ben) = (person(1), person(2));
    let (a, b) = (
        fake.compositor.as_subject(anna.clone()),
        fake.compositor.as_subject(ben),
    );
    let first = a.open(request(&anna)).unwrap();
    a.close(first).unwrap();
    fake.clock.advance(Duration::from_secs(3600));
    b.status();
    assert_eq!(fake.compositor.ring_count(), 0);
    assert_ne!(
        a.open(request(&anna)).unwrap(),
        first,
        "a fresh ring has a fresh nonce"
    );
}

#[test]
fn a_repeated_window_id_is_refused_and_the_window_that_is_there_is_untouched() {
    use fs_engine_compositor_kit::FakeNonceSource;
    let fake = windows_support::fakes_full(
        fs_engine_compositor::windows::CompositorLimits::standard(),
        vec![(windows_support::frontend(), windows_support::description())],
        fs_core_engine_kit::FakeEngineDraw::new(),
        fs_core_engine_contract::ConnectionAudience::Compositor,
        FakeNonceSource::repeating(7),
    );
    let (anna, ben) = (person(1), person(2));
    let (a, b) = (
        fake.compositor.as_subject(anna.clone()),
        fake.compositor.as_subject(ben.clone()),
    );
    let window = a.open(request(&anna)).unwrap();
    let before = a.status();
    // The id source gives the same nonce again, so ben's first id equals anna's: refused, never taken over.
    assert_eq!(
        code(b.open(request(&ben))),
        fs_engine_compositor_contract::EngineCode::NotReady
    );
    assert_eq!(a.status(), before);
    assert_eq!(
        b.status().windows,
        [] as [fs_engine_compositor_contract::WindowStatus; 0]
    );
    assert!(b.raise(window).is_err(), "ben cannot reach anna's window");
    let log = fake.draw.log();
    assert_eq!(log.drawn.len(), 1, "only anna's window was ever drawn");
    assert!(
        log.forgotten.is_empty(),
        "the refused id never got a surface"
    );
}

#[test]
fn a_refused_repeated_id_never_reaches_the_sources_or_the_engine() {
    use fs_engine_compositor_kit::FakeNonceSource;
    use fs_engine_compositor_sources::{Admitted, FormData, ModuleName, Need};
    let fake = windows_support::fakes_full(
        fs_engine_compositor::windows::CompositorLimits::standard(),
        vec![(windows_support::frontend(), windows_support::description())],
        fs_core_engine_kit::FakeEngineDraw::new(),
        fs_core_engine_contract::ConnectionAudience::Compositor,
        FakeNonceSource::repeating(9),
    );
    fake.link.admit_everywhere(
        Admitted {
            module: ModuleName::parse("capture").unwrap(),
            need: Need::at_least(1),
        },
        1,
        vec![FormData {
            form: reference("urn:fs:form:capture"),
            pages: vec![Vec::new()],
        }],
    );
    let (anna, ben) = (person(1), person(2));
    let (a, b) = (
        fake.compositor.as_subject(anna.clone()),
        fake.compositor.as_subject(ben.clone()),
    );
    a.open(request(&anna)).unwrap();
    let reads = fake.link.connects();
    let drawn = fake.draw.log().drawn.len();
    assert_eq!(reads.len(), 1, "anna's window read its source once");
    assert!(b.open(request(&ben)).is_err());
    assert_eq!(
        fake.link.connects(),
        reads,
        "the refused id never reached the module link"
    );
    assert_eq!(
        fake.draw.log().drawn.len(),
        drawn,
        "and nothing was drawn for it"
    );
    assert!(
        fake.draw.log().forgotten.is_empty(),
        "no surface was even opened"
    );
}

#[test]
fn window_ids_are_rfc_9562_version_7_uuids_for_every_subject() {
    let fake = fakes();
    for seat in 1..=4 {
        let person = person(seat);
        let view = fake.compositor.as_subject(person.clone());
        for _ in 0..20 {
            let id = view.open(request(&person)).unwrap();
            let bytes = id.0.as_bytes();
            assert_eq!(bytes[6] >> 4, 7, "version nibble");
            assert_eq!(bytes[8] >> 6, 0b10, "variant bits");
        }
    }
}
