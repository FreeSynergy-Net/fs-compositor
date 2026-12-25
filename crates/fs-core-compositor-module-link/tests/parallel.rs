//! Rows of concurrent connects: the module host holds one lock per module, so the adapter adds no wait of its own.
//!
//! Pattern: Rendezvous rows over a fake starter: a service listens only once BOTH starts have begun, so connects that waited for each
//! other could never finish (the host gives up at its cold-wait bound and the row fails); no wall-clock bound is asserted. The connections
//! are held until the main thread has looked (a barrier), because a dropped connection is not counted.

#![cfg(unix)]

mod support;

use std::sync::Barrier;
use std::time::Duration;

use fs_core_compositor_sources::{Caller, ModuleLink};
use support::rig::{Rig, limits, rig};
use support::{Behaviour, Start, ai, module_name, starter, window};

/// Two services that listen only when both starts have begun.
fn rendezvous() -> Start {
    Start::Listens(Behaviour {
        wait_for_starts: 2,
        ..Behaviour::default()
    })
}

/// One service that is slow to listen (the second caller of the module must wait for it, not start another).
fn slow() -> Start {
    Start::Listens(Behaviour {
        listen_after: Duration::from_millis(300),
        ..Behaviour::default()
    })
}

/// Connects every `(window byte, caller, module)` at once, each on its own thread, and looks (`look`) once all are connected and still
/// held; nothing else.
fn connect_at_once(rig: &Rig, jobs: &[(u8, Caller, &str)], look: impl FnOnce()) {
    let connected = Barrier::new(jobs.len() + 1);
    let released = Barrier::new(jobs.len() + 1);
    std::thread::scope(|scope| {
        for (byte, who, module) in jobs {
            let (connected, released, link) = (&connected, &released, &rig.link);
            scope.spawn(move || {
                let held = link
                    .connect(&window(*byte), who, &module_name(module), &limits())
                    .unwrap();
                connected.wait();
                released.wait();
                drop(held);
            });
        }
        connected.wait();
        look();
        released.wait();
    });
}

/// P-1: two windows connecting to two different modules at once do not wait for each other: both starts are under way at the same time.
#[test]
fn p1_different_modules_do_not_wait_for_each_other() {
    let rig = rig(rendezvous());
    rig.door.allow("tasks", 1);
    rig.door.allow("notes", 1);
    let jobs = [(1, starter(), "tasks"), (2, starter(), "notes")];
    connect_at_once(&rig, &jobs, || {
        assert_eq!(rig.link.connections(), 2);
    });
    assert_eq!(rig.starts(), 2);
}

/// P-2: two callers of one module at once cause ONE start and get their own connections.
#[test]
fn p2_two_callers_of_one_module_start_it_once() {
    let rig = rig(slow());
    rig.door.allow_for("starter", "tasks", 1);
    rig.door.allow_for("ai-seat", "tasks", 1);
    let jobs = [(1, starter(), "tasks"), (1, ai(), "tasks")];
    connect_at_once(&rig, &jobs, || {
        assert_eq!(rig.link.connections(), 2);
    });
    assert_eq!(rig.starts(), 1);
}
