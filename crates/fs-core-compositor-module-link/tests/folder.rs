//! Rows of the dev folder and of a real process: the refusal of the module host for an untrusted folder passes through, and a real
//! service program that ends at once is `unreachable`.
//!
//! Pattern: Conformance rows over the real host (real folder, real process; only the door, the window table, the minter and the clock are fakes).

#![cfg(unix)]

mod support;

use std::os::unix::fs::PermissionsExt as _;
use std::sync::Arc;

use fs_core_compositor_module_link::{LinkPorts, ModuleHostLink};
use fs_core_compositor_sources::{ModuleLink, SourcesCode};
use fs_core_module::installed::OpenRefused;
use fs_core_module::run::{Levels, ProcessStarter};
use support::rig::{folder, limits, settings};
use support::{
    FakeAdmission, FakeMinter, FakeOwners, TestClock, module_name, scratch, starter, window,
};

fn ports(door: &Arc<FakeAdmission>) -> LinkPorts {
    LinkPorts {
        admission: door.clone(),
        owners: Arc::new(FakeOwners),
        minter: Arc::new(FakeMinter::default()),
        clock: Arc::new(TestClock::default()),
    }
}

/// F-1: a dev folder that others may write is refused by the module host; the refusal passes through and nothing is listed.
#[test]
fn f1_a_folder_others_may_write_is_refused() {
    let dir = scratch();
    let install = folder(dir.path(), "#!/bin/sh\n");
    std::fs::set_permissions(&install, std::fs::Permissions::from_mode(0o777)).unwrap();
    let door = Arc::new(FakeAdmission::default());
    let process = Box::new(ProcessStarter::default());
    let opened = ModuleHostLink::open(
        &install,
        0,
        settings(process, dir.path(), Levels::default()),
        ports(&door),
    );
    assert!(matches!(opened, Err(OpenRefused::Folder(_))));
}

/// F-2: a relative folder is refused too (the folder is named in full).
#[test]
fn f2_a_relative_folder_is_refused() {
    let dir = scratch();
    let door = Arc::new(FakeAdmission::default());
    let process = Box::new(ProcessStarter::default());
    let opened = ModuleHostLink::open(
        std::path::Path::new("install"),
        0,
        settings(process, dir.path(), Levels::default()),
        ports(&door),
    );
    assert!(matches!(opened, Err(OpenRefused::NotAbsolute)));
}

/// F-3: a real service program (a shell script) that ends at once never opens its socket: `unreachable`, not a hang.
#[test]
fn f3_a_real_service_that_ends_is_unreachable() {
    let dir = scratch();
    let install = folder(dir.path(), "#!/bin/sh\nexit 0\n");
    let door = Arc::new(FakeAdmission::default());
    door.allow("tasks", 1);
    let process = Box::new(ProcessStarter::default());
    let link = ModuleHostLink::open(
        &install,
        0,
        settings(process, dir.path(), Levels::default()),
        ports(&door),
    )
    .unwrap();
    assert_eq!(link.admitted(&window(1), &starter()).len(), 1);
    let refused = link
        .connect(&window(1), &starter(), &module_name("tasks"), &limits())
        .err()
        .unwrap();
    assert_eq!(refused.code(), SourcesCode::Unreachable);
}
