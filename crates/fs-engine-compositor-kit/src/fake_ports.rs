//! The fakes of the description source and the door of the window table (`fs_engine_compositor::windows`): a description source holding
//! descriptions and a door that counts and denies per subject.
//!
//! Pattern: Fake (a scripted answer behind a port). Written with AI help (Claude Sonnet 5.5).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use fs_core_engine_contract::{DisplayText, IconName};
use fs_core_value::PersonRef;
use fs_engine_compositor::compose::ProgramIdentity;
use fs_engine_compositor::description::Description;
use fs_engine_compositor::windows::{Actor, ActorName, DescriptionSource, Door, Resolved};
use fs_engine_compositor_contract::{
    EngineCode, EngineRefusal, FrontendRef, Target, WindowState, refuse,
};

/// A description source that knows the descriptions it was given and refuses every other frontend with `frontend-unknown`. It resolves
/// the program identity the way the real owner does: from the frontend REFERENCE (the package name in it), never from the description.
#[derive(Clone, Debug, Default)]
pub struct FakeDescriptionSource {
    known: HashMap<FrontendRef, Resolved>,
}

impl FakeDescriptionSource {
    /// A source that knows nothing.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A source that also knows `frontend`; its identity is the package name of the reference (`urn:fs:frontend:tasks:1` is `tasks`)
    /// and the icon `application-x-executable`.
    ///
    /// # Panics
    /// When the reference has no package name or the name is not a valid displayed name.
    #[must_use]
    pub fn with(self, frontend: FrontendRef, description: Description) -> Self {
        let text = frontend.0.canonical();
        let package = text
            .strip_prefix("urn:fs:frontend:")
            .and_then(|rest| rest.split(':').next())
            .expect("a frontend reference of the package form");
        let identity = ProgramIdentity {
            program: DisplayText::new(package).expect("a valid text"),
            icon: IconName::parse("application-x-executable").expect("a valid name"),
        };
        self.with_identity(frontend, description, identity)
    }

    /// A source that also knows `frontend` with an identity chosen by the test.
    #[must_use]
    pub fn with_identity(
        mut self,
        frontend: FrontendRef,
        description: Description,
        identity: ProgramIdentity,
    ) -> Self {
        self.known.insert(
            frontend,
            Resolved {
                description,
                identity,
            },
        );
        self
    }
}

impl DescriptionSource for FakeDescriptionSource {
    fn description(&self, frontend: &FrontendRef) -> Result<Resolved, EngineRefusal> {
        self.known
            .get(frontend)
            .cloned()
            .ok_or_else(|| refuse(EngineCode::FrontendUnknown))
    }
}

/// A door that allows everyone, except the persons it was told to deny; it counts every question. Clones share the answers.
#[derive(Clone, Debug, Default)]
pub struct FakeDoor {
    state: Arc<Mutex<DoorState>>,
}

#[derive(Debug, Default)]
struct DoorState {
    denied: Vec<PersonRef>,
    denied_read: Vec<PersonRef>,
    denied_actors: Vec<ActorName>,
    asked: u64,
    reads_asked: u64,
}

impl FakeDoor {
    /// A door that allows everyone.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// From now on `person` is denied (a state of yesterday is no right today).
    ///
    /// # Panics
    /// Never: the lock of the fake is not held across a panic.
    pub fn deny(&self, person: PersonRef) {
        self.state
            .lock()
            .expect("the door lock")
            .denied
            .push(person);
    }

    /// From now on `actor` is refused for every word (opening and reading), whoever the subject is.
    ///
    /// # Panics
    /// Never: the lock of the fake is not held across a panic.
    pub fn deny_actor(&self, actor: ActorName) {
        self.state
            .lock()
            .expect("the door lock")
            .denied_actors
            .push(actor);
    }

    /// From now on `person` may not read any target (`render`).
    ///
    /// # Panics
    /// Never: the lock of the fake is not held across a panic.
    pub fn deny_read(&self, person: PersonRef) {
        self.state
            .lock()
            .expect("the door lock")
            .denied_read
            .push(person);
    }

    /// How often the door was asked whether a target may be read.
    ///
    /// # Panics
    /// Never: the lock of the fake is not held across a panic.
    #[must_use]
    pub fn reads_asked(&self) -> u64 {
        self.state.lock().expect("the door lock").reads_asked
    }

    /// From now on nobody is denied (opening or reading).
    ///
    /// # Panics
    /// Never: the lock of the fake is not held across a panic.
    pub fn allow_all(&self) {
        let mut state = self.state.lock().expect("the door lock");
        state.denied.clear();
        state.denied_read.clear();
        state.denied_actors.clear();
    }

    /// How often the door was asked.
    ///
    /// # Panics
    /// Never: the lock of the fake is not held across a panic.
    #[must_use]
    pub fn asked(&self) -> u64 {
        self.state.lock().expect("the door lock").asked
    }
}

impl Door for FakeDoor {
    fn may_open(
        &self,
        subject: &PersonRef,
        actor: &Actor,
        _state: &WindowState,
    ) -> Result<(), EngineRefusal> {
        let mut state = self.state.lock().expect("the door lock");
        state.asked += 1;
        if state.denied.contains(subject) || state.denied_actors.contains(actor.name()) {
            return Err(refuse(EngineCode::RestoreRefused));
        }
        Ok(())
    }

    fn may_read(
        &self,
        subject: &PersonRef,
        actor: &Actor,
        _target: &Target,
    ) -> Result<(), EngineRefusal> {
        let mut state = self.state.lock().expect("the door lock");
        state.reads_asked += 1;
        if state.denied_read.contains(subject) || state.denied_actors.contains(actor.name()) {
            return Err(refuse(EngineCode::TargetUnknown));
        }
        Ok(())
    }
}
