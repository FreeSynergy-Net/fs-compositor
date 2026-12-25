//! Fakes of the four ports of the border: the door, the window table, the minter and the clock.
//!
//! Pattern: Test Double (scripted answers behind a port).

#![allow(dead_code)]

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::time::Duration;

use fs_core_compositor_module_link::{
    Actor, Admission, AdmissionRefused, Clock, MintRefused, MintRequest, Minter, Subject,
    WindowOwner,
};
use fs_core_compositor_sources::{ModuleName, Need, WindowId};
use fs_core_connector::Signed;

use super::subject;

/// The door: per (subject, actor) the modules it admits and what the window needs from each.
#[derive(Default)]
pub struct FakeAdmission {
    allowed: Mutex<HashMap<(String, String), Need>>,
}

impl FakeAdmission {
    /// Admits `module` for the starter.
    pub fn allow(&self, module: &str, need: u32) {
        self.allow_for("starter", module, need);
    }

    /// Admits `module` for the actor `actor`.
    pub fn allow_for(&self, actor: &str, module: &str, need: u32) {
        self.allowed
            .lock()
            .unwrap()
            .insert((actor.to_owned(), module.to_owned()), Need::at_least(need));
    }

    /// Takes the admission of `actor` for `module` back (a revoked admission).
    pub fn revoke(&self, actor: &str, module: &str) {
        self.allowed
            .lock()
            .unwrap()
            .remove(&(actor.to_owned(), module.to_owned()));
    }
}

impl Admission for FakeAdmission {
    fn may_connect(
        &self,
        subject: &Subject,
        actor: &Actor,
        module: &ModuleName,
    ) -> Result<Need, AdmissionRefused> {
        assert_eq!(subject, &super::subject());
        self.allowed
            .lock()
            .unwrap()
            .get(&(actor.0.clone(), module.as_str().to_owned()))
            .copied()
            .ok_or(AdmissionRefused)
    }
}

/// The window table: windows 1 and 2 belong to the one subject; any other window is unknown.
pub struct FakeOwners;

impl WindowOwner for FakeOwners {
    fn subject_of(&self, window: &WindowId) -> Option<Subject> {
        matches!(window.0.as_bytes()[0], 1 | 2).then(subject)
    }
}

/// The minter: the stamp bytes are the id of the connection (the rule of the fake service). It counts its calls and can refuse.
#[derive(Default)]
pub struct FakeMinter {
    pub calls: AtomicU32,
    pub refuse: AtomicBool,
    pub audiences: Mutex<Vec<String>>,
    pub actors: Mutex<Vec<String>>,
}

impl Minter for FakeMinter {
    fn mint(&self, request: &MintRequest) -> Result<Signed, MintRefused> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.audiences
            .lock()
            .unwrap()
            .push(request.audience.as_str().to_owned());
        self.actors.lock().unwrap().push(request.actor.0.clone());
        if self.refuse.load(Ordering::SeqCst) {
            return Err(MintRefused);
        }
        Ok(Signed {
            bytes: request.connection.to_vec(),
            signature: [0; 64],
        })
    }
}

/// A clock that moves only with `advance`.
#[derive(Default)]
pub struct TestClock(AtomicU64);

impl TestClock {
    pub fn advance(&self, by: Duration) {
        self.0
            .fetch_add(u64::try_from(by.as_millis()).unwrap(), Ordering::SeqCst);
    }
}

impl Clock for TestClock {
    fn now(&self) -> Duration {
        Duration::from_millis(self.0.load(Ordering::SeqCst))
    }
}
