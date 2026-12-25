//! The rig of the rows: a dev folder with the modules `tasks` and `notes`, a link over a fake starter and the fakes of the four ports.
//!
//! Pattern: Test Fixture.

use std::os::unix::fs::PermissionsExt as _;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use fs_core_compositor_module_link::{HostSettings, LinkPorts, ModuleHostLink};
use fs_core_compositor_sources::Limits;
use fs_core_module::run::{Levels, Starter};

use super::{
    Behaviour, FakeAdmission, FakeMinter, FakeOwners, FakeStarter, ONE_FORM, Seen, Start,
    TestClock, module, scratch,
};

pub struct Rig {
    pub link: ModuleHostLink,
    pub seen: Arc<Seen>,
    pub door: Arc<FakeAdmission>,
    pub minter: Arc<FakeMinter>,
    pub clock: Arc<TestClock>,
    pub dir: tempfile::TempDir,
}

impl Rig {
    pub fn page_calls(&self) -> u32 {
        self.seen.page_calls.load(Ordering::SeqCst)
    }

    pub fn starts(&self) -> u32 {
        self.seen.starts.load(Ordering::SeqCst)
    }
}

pub fn host_limits() -> fs_core_module::run::Limits {
    fs_core_module::run::Limits {
        cold_wait: Duration::from_secs(5),
        step_first: Duration::from_millis(5),
        step_longest: Duration::from_millis(20),
        call: Duration::from_secs(2),
        end_grace: Duration::from_millis(50),
        ..fs_core_module::run::Limits::default()
    }
}

/// Limits of a connection: big pages, 8 pages, idle drop 60 s.
pub fn limits() -> Limits {
    Limits::new(1 << 20, 8, Duration::from_secs(60)).unwrap()
}

pub fn settings(starter: Box<dyn Starter>, dir: &std::path::Path, levels: Levels) -> HostSettings {
    let runtime = dir.join("run");
    std::fs::create_dir_all(&runtime).unwrap();
    std::fs::set_permissions(&runtime, std::fs::Permissions::from_mode(0o700)).unwrap();
    HostSettings {
        starter,
        runtime_dir: runtime,
        limits: host_limits(),
        levels,
    }
}

/// Makes the dev folder `<dir>/install` with `tasks` and `notes` (the service program is `program`).
pub fn folder(dir: &std::path::Path, program: &str) -> std::path::PathBuf {
    let install = dir.join("install");
    std::fs::create_dir(&install).unwrap();
    std::fs::set_permissions(&install, std::fs::Permissions::from_mode(0o755)).unwrap();
    module(&install, "tasks", ONE_FORM, program);
    module(&install, "notes", ONE_FORM, program);
    install
}

pub fn rig_levels(how: Start, levels: Levels) -> Rig {
    let dir = scratch();
    let install = folder(dir.path(), "#!/bin/sh\n");
    let seen = Arc::new(Seen::default());
    let starter = Box::new(FakeStarter {
        how,
        seen: Arc::clone(&seen),
    });
    let door = Arc::new(FakeAdmission::default());
    let minter = Arc::new(FakeMinter::default());
    let clock = Arc::new(TestClock::default());
    let ports = LinkPorts {
        admission: door.clone(),
        owners: Arc::new(FakeOwners),
        minter: minter.clone(),
        clock: clock.clone(),
    };
    let link =
        ModuleHostLink::open(&install, 0, settings(starter, dir.path(), levels), ports).unwrap();
    Rig {
        link,
        seen,
        door,
        minter,
        clock,
        dir,
    }
}

pub fn rig(how: Start) -> Rig {
    rig_levels(how, Levels::default())
}

pub fn listening() -> Start {
    Start::Listens(Behaviour::default())
}
