//! Rows of the sources port against the fake: the binding rule (a connection is bound to its window), admission, refusals.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::time::Duration;

use fs_core_compositor_kit::FakeModuleLink;
use fs_core_compositor_sources::{
    Actor, Admitted, Caller, FormData, Limits, ModuleLink, ModuleName, Need, SourcesCode, Subject,
    Wanted, WindowId,
};
use fs_core_value::{ObjectId, Reference};

fn window(byte: u8) -> WindowId {
    WindowId(object_id(byte))
}

fn caller(actor: &str) -> Caller {
    Caller {
        subject: Subject("person-1".to_owned()),
        actor: Actor(actor.to_owned()),
    }
}

fn form() -> Reference {
    Reference::parse("https://example.org/forms/tasks").unwrap()
}

fn module() -> ModuleName {
    ModuleName::parse("fs-module-tasks").unwrap()
}

fn limits() -> Limits {
    Limits::new(4096, 8, Duration::from_secs(30)).unwrap()
}

fn link() -> FakeModuleLink {
    let link = FakeModuleLink::new();
    let data = FormData {
        form: form(),
        pages: vec![b"page".to_vec()],
    };
    for byte in [1, 2] {
        let admitted = Admitted {
            module: module(),
            need: Need::at_least(1),
        };
        link.admit(window(byte), admitted, 3, vec![data.clone()]);
    }
    link
}

#[test]
fn a_connection_reads_for_its_own_window() {
    let link = link();
    let read = link
        .connect(&window(1), &caller("starter"), &module(), &limits())
        .unwrap();
    assert_eq!(read.window(), &window(1));
    assert_eq!(read.level(), 3);
    let pages = fs_core_compositor_sources::read_forms(
        &*read,
        &Wanted::new(window(1), caller("starter"), vec![form()]),
    )
    .unwrap();
    assert_eq!(pages[0].pages, [b"page".to_vec()]);
    read.beat().unwrap();
    assert_eq!(link.beats(), 1);
}

#[test]
fn a_connection_of_window_a_cannot_read_for_window_b() {
    let link = link();
    let read_a = link
        .connect(&window(1), &caller("starter"), &module(), &limits())
        .unwrap();
    let refused = fs_core_compositor_sources::read_forms(
        &*read_a,
        &Wanted::new(window(2), caller("starter"), vec![form()]),
    )
    .unwrap_err();
    assert_eq!(refused.code(), SourcesCode::WindowMismatch);
}

#[test]
fn a_module_that_is_not_admitted_for_the_window_cannot_be_connected() {
    let link = link();
    assert_eq!(
        link.admitted(&window(3), &caller("starter")),
        [] as [fs_core_compositor_sources::Admitted; 0]
    );
    let refused = link
        .connect(&window(3), &caller("starter"), &module(), &limits())
        .err()
        .unwrap();
    assert_eq!(refused.code(), SourcesCode::NotAdmitted);
}

#[test]
fn an_unreachable_module_and_an_unknown_form_are_coded_refusals() {
    let link = link();
    let read = link
        .connect(&window(1), &caller("starter"), &module(), &limits())
        .unwrap();
    let other = Reference::parse("https://example.org/forms/other").unwrap();
    let refused = fs_core_compositor_sources::read_forms(
        &*read,
        &Wanted::new(window(1), caller("starter"), vec![other]),
    )
    .unwrap_err();
    assert_eq!(refused.code(), SourcesCode::FormUnknown);
    link.make_unreachable(module());
    let refused = link
        .connect(&window(1), &caller("starter"), &module(), &limits())
        .err()
        .unwrap();
    assert_eq!(refused.code(), SourcesCode::Unreachable);
}

#[test]
fn a_module_admitted_for_one_caller_is_not_readable_by_another() {
    let link = FakeModuleLink::new();
    let admitted = Admitted {
        module: module(),
        need: Need::at_least(1),
    };
    link.admit_for_caller(caller("starter"), admitted, 3, Vec::new());
    assert_eq!(link.admitted(&window(1), &caller("starter")).len(), 1);
    assert_eq!(
        link.admitted(&window(1), &caller("ai-seat")),
        [] as [fs_core_compositor_sources::Admitted; 0]
    );
    let refused = link
        .connect(&window(1), &caller("ai-seat"), &module(), &limits())
        .err()
        .unwrap();
    assert_eq!(refused.code(), SourcesCode::NotAdmitted);
}

/// An object id of version 7 made of `byte`.
fn object_id(byte: u8) -> ObjectId {
    let mut bytes = [byte; 16];
    bytes[6] = 0x70;
    bytes[8] = 0x80;
    ObjectId::from_bytes(bytes).unwrap()
}
