//! Rows of the caller of a word: the actor changes from word to word inside one window, so admission, connection and stamp are per
//! (window, actor), never per window.
//!
//! Pattern: Conformance rows - one test per rule (W1: an AI word never reads with the admission of the starter).

#![cfg(unix)]

mod support;

use std::sync::atomic::Ordering;
use std::time::Duration;

use fs_core_compositor_module_link::{Actor, Caller, Subject};
use fs_core_compositor_sources::{ModuleLink, SourcesCode, Wanted, read_forms};
use fs_core_value::Reference;
use support::rig::{limits, listening, rig};
use support::{ai, module_name, starter, window};

fn tasks_form() -> Reference {
    Reference::parse("urn:fs:form:tasks").unwrap()
}

fn code<T>(result: Result<T, fs_core_compositor_sources::SourcesRefusal>) -> SourcesCode {
    match result {
        Ok(_) => panic!("expected a refusal"),
        Err(refusal) => refusal.code(),
    }
}

/// C-1 (a): a module admitted for the starter but not for the AI is not listed and not connectable for the AI word, and the other way round.
#[test]
fn c1_an_ai_word_uses_the_admission_of_the_ai() {
    let rig = rig(listening());
    rig.door.allow_for("starter", "tasks", 1);
    rig.door.allow_for("ai-seat", "notes", 1);
    let names = |caller| {
        rig.link
            .admitted(&window(1), &caller)
            .into_iter()
            .map(|a| a.module.as_str().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(names(starter()), ["tasks"]);
    assert_eq!(names(ai()), ["notes"]);
    let tasks = module_name("tasks");
    let notes = module_name("notes");
    assert_eq!(
        code(rig.link.connect(&window(1), &ai(), &tasks, &limits())),
        SourcesCode::NotAdmitted
    );
    assert_eq!(
        code(rig.link.connect(&window(1), &starter(), &notes, &limits())),
        SourcesCode::NotAdmitted
    );
    assert!(
        rig.link
            .connect(&window(1), &ai(), &notes, &limits())
            .is_ok()
    );
}

/// C-2 (b): two actors on one window have two connections, each with its own stamps; the same actor on the same window shares one.
#[test]
fn c2_two_actors_on_one_window_have_two_connections() {
    let rig = rig(listening());
    rig.door.allow_for("starter", "tasks", 1);
    rig.door.allow_for("ai-seat", "tasks", 1);
    let tasks = module_name("tasks");
    let by_starter = rig
        .link
        .connect(&window(1), &starter(), &tasks, &limits())
        .unwrap();
    let by_ai = rig
        .link
        .connect(&window(1), &ai(), &tasks, &limits())
        .unwrap();
    let again = rig
        .link
        .connect(&window(1), &starter(), &tasks, &limits())
        .unwrap();
    assert_eq!(rig.link.connections(), 2);
    assert_eq!((by_starter.caller(), by_ai.caller()), (&starter(), &ai()));
    assert_eq!(again.caller(), &starter());
    for (connection, who) in [(&by_starter, starter()), (&by_ai, ai())] {
        let wanted = Wanted::new(window(1), who, vec![tasks_form()]);
        assert_eq!(read_forms(connection.as_ref(), &wanted).unwrap().len(), 1);
    }
    let actors = rig.minter.actors.lock().unwrap().clone();
    assert!(actors.iter().any(|a| a == "starter") && actors.iter().any(|a| a == "ai-seat"));
    // the stamp of every call names the actor of its own connection: 3 calls each (hello and two pages) for the two reads
    assert_eq!(actors.iter().filter(|a| *a == "ai-seat").count(), 3);
}

/// C-3 (c): a read through the starter's connection with the AI's caller is refused before the module is asked.
#[test]
fn c3_a_connection_reads_only_for_its_caller() {
    let rig = rig(listening());
    rig.door.allow_for("starter", "tasks", 1);
    rig.door.allow_for("ai-seat", "tasks", 1);
    let connection = rig
        .link
        .connect(&window(1), &starter(), &module_name("tasks"), &limits())
        .unwrap();
    let wanted = Wanted::new(window(1), ai(), vec![tasks_form()]);
    assert_eq!(
        code(read_forms(connection.as_ref(), &wanted)),
        SourcesCode::CallerMismatch
    );
    assert_eq!(rig.page_calls(), 0);
}

/// C-4 (d): the idle drop is per connection: the AI beats, the starter does not, only the starter's connection is dropped.
#[test]
fn c4_idle_drop_is_per_connection() {
    let rig = rig(listening());
    rig.door.allow_for("starter", "tasks", 1);
    rig.door.allow_for("ai-seat", "tasks", 1);
    let tasks = module_name("tasks");
    let by_starter = rig
        .link
        .connect(&window(1), &starter(), &tasks, &limits())
        .unwrap();
    let by_ai = rig
        .link
        .connect(&window(1), &ai(), &tasks, &limits())
        .unwrap();
    rig.clock.advance(Duration::from_secs(40));
    by_ai.beat().unwrap();
    rig.clock.advance(Duration::from_secs(40));
    assert_eq!(rig.link.sweep(), 1);
    assert_eq!(rig.link.connections(), 1);
    let own = Wanted::new(window(1), starter(), vec![tasks_form()]);
    assert_eq!(
        code(read_forms(by_starter.as_ref(), &own)),
        SourcesCode::ConnectionClosed
    );
    let ai_read = Wanted::new(window(1), ai(), vec![tasks_form()]);
    assert!(read_forms(by_ai.as_ref(), &ai_read).is_ok());
}

/// C-5: a caller of another subject cannot name this window: nothing is listed and nothing connects, and no stamp is asked.
#[test]
fn c5_a_caller_of_another_subject_is_not_admitted() {
    let rig = rig(listening());
    rig.door.allow("tasks", 1);
    let stranger = Caller {
        subject: Subject("person-2".to_owned()),
        actor: Actor("starter".to_owned()),
    };
    assert!(rig.link.admitted(&window(1), &stranger).is_empty());
    let refused = rig
        .link
        .connect(&window(1), &stranger, &module_name("tasks"), &limits());
    assert_eq!(code(refused), SourcesCode::NotAdmitted);
    assert_eq!(rig.minter.calls.load(Ordering::SeqCst), 0);
}
