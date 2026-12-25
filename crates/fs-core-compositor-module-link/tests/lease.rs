//! Rows of the bounds and the lease of a connection: the page bounds of `Limits` and the idle drop on the injected clock.
//!
//! Pattern: Conformance rows - one test per rule; the clock moves only when a test says so.

#![cfg(unix)]

mod support;

use std::time::Duration;

use fs_core_compositor_sources::{ModuleLink, SourcesCode, Wanted, read_forms};
use fs_core_value::Reference;
use support::rig::{limits, listening, rig};
use support::{Behaviour, Start, module_name, starter, window};

fn code<T>(result: Result<T, fs_core_compositor_sources::SourcesRefusal>) -> SourcesCode {
    match result {
        Ok(_) => panic!("expected a refusal"),
        Err(refusal) => refusal.code(),
    }
}

fn tasks_form() -> Reference {
    Reference::parse("urn:fs:form:tasks").unwrap()
}

/// L-12: the bounds of the limits hold: more pages than `max_pages` is refused, not cut.
#[test]
fn l12_more_pages_than_the_bound_are_refused() {
    let rig = rig(Start::Listens(Behaviour {
        pages: 3,
        ..Behaviour::default()
    }));
    rig.door.allow("tasks", 1);
    let few = fs_core_compositor_sources::Limits::new(1 << 20, 2, Duration::from_secs(60)).unwrap();
    let connection = rig
        .link
        .connect(&window(1), &starter(), &module_name("tasks"), &few)
        .unwrap();
    let wanted = Wanted::new(window(1), starter(), vec![tasks_form()]);
    let refused = read_forms(connection.as_ref(), &wanted).unwrap_err();
    assert_eq!(refused.code(), SourcesCode::Unreachable);
    let tiny = fs_core_compositor_sources::Limits::new(1, 8, Duration::from_secs(60)).unwrap();
    let connection = rig
        .link
        .connect(&window(1), &starter(), &module_name("tasks"), &tiny)
        .unwrap();
    assert_eq!(
        code(read_forms(connection.as_ref(), &wanted)),
        SourcesCode::Unreachable
    );
}

/// L-13: a connection without a beat is dropped after `idle_drop`: the next word and the sweep see it closed.
#[test]
fn l13_an_idle_connection_is_dropped() {
    let rig = rig(listening());
    rig.door.allow("tasks", 1);
    let connection = rig
        .link
        .connect(&window(1), &starter(), &module_name("tasks"), &limits())
        .unwrap();
    assert_eq!(rig.link.connections(), 1);
    rig.clock.advance(Duration::from_secs(61));
    assert_eq!(rig.link.sweep(), 1);
    assert_eq!(rig.link.connections(), 0);
    assert_eq!(code(connection.beat()), SourcesCode::ConnectionClosed);
    let wanted = Wanted::new(window(1), starter(), vec![tasks_form()]);
    assert_eq!(
        code(read_forms(connection.as_ref(), &wanted)),
        SourcesCode::ConnectionClosed
    );
}

/// L-14: a beat renews the lease; a connection that beats is kept past the idle time of its first moment.
#[test]
fn l14_a_beat_keeps_the_connection() {
    let rig = rig(listening());
    rig.door.allow("tasks", 1);
    let connection = rig
        .link
        .connect(&window(1), &starter(), &module_name("tasks"), &limits())
        .unwrap();
    rig.clock.advance(Duration::from_secs(40));
    connection.beat().unwrap();
    rig.clock.advance(Duration::from_secs(40));
    assert_eq!(rig.link.sweep(), 0);
    let wanted = Wanted::new(window(1), starter(), vec![tasks_form()]);
    assert!(read_forms(connection.as_ref(), &wanted).is_ok());
    // a connection that is dropped by the feed is forgotten by the link
    drop(connection);
    assert_eq!(rig.link.sweep(), 0);
    assert_eq!(rig.link.connections(), 0);
}
