//! Rows of the adapter on the module host: who is listed and who may connect, the codes of the refusals, the binding to the window, the
//! reading of pages and the idle drop. Real: the dev folder, the host, the socket, the framing and the connector client. Fake: the door, the
//! window table, the minter, the clock and the process of the service (a thread behind a fake starter).
//!
//! Pattern: Conformance rows - one test per rule of the port (M1: not admitted is neither listed nor connectable; a connection reads only
//! for its window).

#![cfg(unix)]

mod support;

use std::sync::atomic::Ordering;

use fs_core_compositor_sources::{ModuleLink, Need, SourcesCode, Wanted, read_forms};
use fs_core_module::run::Levels;
use fs_core_value::Reference;
use support::rig::{limits, listening, rig, rig_levels};
use support::{Behaviour, Start, module_name, starter, window};

fn form(text: &str) -> Reference {
    Reference::parse(text).unwrap()
}

/// The number parameter `key` of a refusal.
fn number(refusal: &fs_core_compositor_sources::SourcesRefusal, key: &str) -> Option<u64> {
    refusal.params().find_map(|(name, value)| match value {
        fs_core_code::Param::Number(number) if name == key => Some(*number),
        _ => None,
    })
}

fn tasks_form() -> Reference {
    form("urn:fs:form:tasks")
}

fn code<T>(result: Result<T, fs_core_compositor_sources::SourcesRefusal>) -> SourcesCode {
    match result {
        Ok(_) => panic!("expected a refusal"),
        Err(refusal) => refusal.code(),
    }
}

/// L-1: only the modules the door admits are listed, with the need the door names; a window nobody owns gets nothing.
#[test]
fn l1_only_admitted_modules_are_listed() {
    let rig = rig(listening());
    rig.door.allow("tasks", 1);
    let listed = rig.link.admitted(&window(1), &starter());
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].module, module_name("tasks"));
    assert_eq!(listed[0].need, Need::at_least(1));
    assert!(rig.link.admitted(&window(9), &starter()).is_empty());
}

/// L-2: a module that is not admitted is not connectable: refused before anything starts and before any stamp is asked.
#[test]
fn l2_a_module_that_is_not_admitted_is_not_connectable() {
    let rig = rig(listening());
    rig.door.allow("tasks", 1);
    let refused = rig
        .link
        .connect(&window(1), &starter(), &module_name("notes"), &limits());
    assert_eq!(code(refused), SourcesCode::NotAdmitted);
    let unowned = rig
        .link
        .connect(&window(9), &starter(), &module_name("tasks"), &limits());
    assert_eq!(code(unowned), SourcesCode::NotAdmitted);
    assert_eq!(
        (rig.starts(), rig.minter.calls.load(Ordering::SeqCst)),
        (0, 0)
    );
}

/// L-3: an admitted module that is not installed answers `not-admitted` too (the window learns nothing about what is installed).
#[test]
fn l3_a_module_that_is_not_installed_is_not_admitted() {
    let rig = rig(listening());
    rig.door.allow("ghost", 1);
    let refused = rig
        .link
        .connect(&window(1), &starter(), &module_name("ghost"), &limits());
    assert_eq!(code(refused), SourcesCode::NotAdmitted);
    assert!(rig.link.admitted(&window(1), &starter()).is_empty());
}

/// L-4: a connection reads the pages of a declared form through the one entry `read_forms`; every call carries a fresh stamp for the module.
#[test]
fn l4_pages_of_a_declared_form_are_read() {
    let rig = rig(listening());
    rig.door.allow("tasks", 1);
    let connection = rig
        .link
        .connect(&window(1), &starter(), &module_name("tasks"), &limits())
        .unwrap();
    assert_eq!((connection.level(), connection.window()), (1, &window(1)));
    let wanted = Wanted::new(window(1), starter(), vec![tasks_form()]);
    let data = read_forms(connection.as_ref(), &wanted).unwrap();
    assert_eq!(data.len(), 1);
    assert_eq!(data[0].form, tasks_form());
    assert_eq!(data[0].pages.len(), 2);
    assert_eq!(rig.page_calls(), 2);
    // the hello and the two page calls: three stamps, all for the module
    assert_eq!(rig.minter.calls.load(Ordering::SeqCst), 3);
    assert!(
        rig.minter
            .audiences
            .lock()
            .unwrap()
            .iter()
            .all(|a| a == "tasks")
    );
}

/// L-5: a form the module does not declare is `form-unknown` and nothing is asked of the module.
#[test]
fn l5_an_undeclared_form_is_unknown() {
    let rig = rig(listening());
    rig.door.allow("tasks", 1);
    let connection = rig
        .link
        .connect(&window(1), &starter(), &module_name("tasks"), &limits())
        .unwrap();
    for text in ["urn:fs:form:other", "https://example.org/forms/tasks"] {
        let wanted = Wanted::new(window(1), starter(), vec![tasks_form(), form(text)]);
        assert_eq!(
            code(read_forms(connection.as_ref(), &wanted)),
            SourcesCode::FormUnknown
        );
    }
    assert_eq!(rig.page_calls(), 0);
}

/// L-6 (M1): the connection is bound to its window; a request of another window is refused before the module is asked.
#[test]
fn l6_a_connection_reads_only_for_its_window() {
    let rig = rig(listening());
    rig.door.allow("tasks", 1);
    let connection = rig
        .link
        .connect(&window(1), &starter(), &module_name("tasks"), &limits())
        .unwrap();
    let other = Wanted::new(window(2), starter(), vec![tasks_form()]);
    let refused = read_forms(connection.as_ref(), &other).unwrap_err();
    assert_eq!(refused.code(), SourcesCode::WindowMismatch);
    assert_eq!(rig.page_calls(), 0);
}

/// L-7: a service that cannot be started is `unreachable`.
#[test]
fn l7_a_service_that_dies_is_unreachable() {
    let rig = rig(Start::Dies);
    rig.door.allow("tasks", 1);
    let refused = rig
        .link
        .connect(&window(1), &starter(), &module_name("tasks"), &limits());
    assert_eq!(code(refused), SourcesCode::Unreachable);
}

/// L-8: a module below the minimum of the host is `version-too-old`, above its maximum `version-too-new`, both with `wanted` and `offered`.
#[test]
fn l8_the_levels_of_the_host_map_to_the_version_codes() {
    let old = rig_levels(
        Start::Listens(Behaviour {
            level: 1,
            ..Behaviour::default()
        }),
        Levels {
            minimum: 2,
            maximum: 3,
        },
    );
    old.door.allow("tasks", 1);
    let refused = old
        .link
        .connect(&window(1), &starter(), &module_name("tasks"), &limits())
        .err()
        .unwrap();
    assert_eq!(refused.code(), SourcesCode::VersionTooOld);
    assert_eq!(number(&refused, "offered"), Some(1));
    assert_eq!(number(&refused, "wanted"), Some(2));
    let new = rig_levels(
        Start::Listens(Behaviour {
            level: 5,
            ..Behaviour::default()
        }),
        Levels {
            minimum: 1,
            maximum: 3,
        },
    );
    new.door.allow("tasks", 1);
    let refused = new
        .link
        .connect(&window(1), &starter(), &module_name("tasks"), &limits());
    assert_eq!(code(refused), SourcesCode::VersionTooNew);
}

/// L-9: the window needs a higher level than the module speaks: `version-too-old`.
#[test]
fn l9_a_need_above_the_level_of_the_module_is_too_old() {
    let rig = rig(listening());
    rig.door.allow("tasks", 2);
    let refused = rig
        .link
        .connect(&window(1), &starter(), &module_name("tasks"), &limits());
    assert_eq!(code(refused), SourcesCode::VersionTooOld);
}

/// L-10: the minter gives no stamp: `not-admitted`, and the module never answered.
#[test]
fn l10_no_stamp_is_not_admitted() {
    let rig = rig(listening());
    rig.door.allow("tasks", 1);
    rig.minter.refuse.store(true, Ordering::SeqCst);
    let refused = rig
        .link
        .connect(&window(1), &starter(), &module_name("tasks"), &limits());
    assert_eq!(code(refused), SourcesCode::NotAdmitted);
}

/// L-11: a module that refuses a page call (its own door check) is `not-admitted`.
#[test]
fn l11_a_refused_page_call_is_not_admitted() {
    let rig = rig(Start::Listens(Behaviour {
        refuse_page: true,
        ..Behaviour::default()
    }));
    rig.door.allow("tasks", 1);
    let connection = rig
        .link
        .connect(&window(1), &starter(), &module_name("tasks"), &limits())
        .unwrap();
    let wanted = Wanted::new(window(1), starter(), vec![tasks_form()]);
    assert_eq!(
        code(read_forms(connection.as_ref(), &wanted)),
        SourcesCode::NotAdmitted
    );
}
