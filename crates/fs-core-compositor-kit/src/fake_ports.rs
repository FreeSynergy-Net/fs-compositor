//! The fakes of the ports of the window table (`fs_core_compositor::windows`): a description source holding descriptions, a door that
//! counts and denies per subject, a clock that only moves when a test says so and a deterministic nonce source.
//!
//! Pattern: Fake (a scripted answer behind a port). Written with AI help (Claude Sonnet 5.5).

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use fs_core_compositor::compose::ProgramIdentity;
use fs_core_compositor::description::{Description, Name};
use fs_core_compositor::windows::{
    Actor, ActorName, Clock, DescriptionSource, Door, Moment, NonceSource, Resolved, Views,
};
use fs_core_compositor_contract::{
    EngineCode, EngineRefusal, FrontendRef, Target, WindowState, refuse,
};
use fs_core_compositor_sources::Caller;
use fs_core_engine_contract::{DisplayText, IconName};
use fs_core_value::PersonRef;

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

/// A clock that stands still until a test moves it. Clones share the time.
#[derive(Clone, Debug, Default)]
pub struct FakeClock {
    millis: Arc<AtomicU64>,
}

impl FakeClock {
    /// A clock at moment 0.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Moves the clock forward by `by`.
    pub fn advance(&self, by: Duration) {
        let step = u64::try_from(by.as_millis()).unwrap_or(u64::MAX);
        self.millis.fetch_add(step, Ordering::SeqCst);
    }
}

impl Clock for FakeClock {
    fn now(&self) -> Moment {
        Moment::from_millis(self.millis.load(Ordering::SeqCst))
    }
}

/// A nonce source that counts 1, 2, 3 ... (deterministic, for tests; a real source gives random values). Clones share the count.
#[derive(Clone, Debug, Default)]
pub struct FakeNonceSource {
    next: Arc<AtomicU64>,
    constant: Option<u64>,
}

impl FakeNonceSource {
    /// A source whose first nonce is 1.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A BAD source that always gives `nonce` (to prove that a repeated id is refused).
    #[must_use]
    pub fn repeating(nonce: u64) -> Self {
        Self {
            next: Arc::default(),
            constant: Some(nonce),
        }
    }
}

impl NonceSource for FakeNonceSource {
    fn fresh(&self) -> u64 {
        self.constant
            .unwrap_or_else(|| self.next.fetch_add(1, Ordering::SeqCst) + 1)
    }
}

/// Live views a test sets and changes: a view shows the text last set for its name, and nothing before. Clones share the texts.
#[derive(Clone, Debug, Default)]
pub struct FakeViews {
    shown: Arc<Mutex<HashMap<String, String>>>,
    hidden_from_ai: Arc<Mutex<std::collections::HashSet<String>>>,
}

impl FakeViews {
    /// No view shows anything.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The view `name` shows `text` from now on.
    ///
    /// # Panics
    /// When the lock of another test thread was poisoned.
    pub fn show(&self, name: &str, text: &str) {
        self.shown
            .lock()
            .expect("fake views lock")
            .insert(name.to_owned(), text.to_owned());
    }
}

impl FakeViews {
    /// The view `name` shows nothing to an AI actor (a ceiling of the AI seat), while a starter still reads it.
    ///
    /// # Panics
    /// When the lock of another test thread was poisoned.
    pub fn hide_from_ai(&self, name: &str) {
        self.hidden_from_ai
            .lock()
            .expect("fake views lock")
            .insert(name.to_owned());
    }
}

impl Views for FakeViews {
    fn text(&self, caller: &Caller, view: &Name) -> Option<String> {
        let ai = caller.actor.0.starts_with("ai:");
        if ai
            && self
                .hidden_from_ai
                .lock()
                .expect("fake views lock")
                .contains(view.as_str())
        {
            return None;
        }
        self.shown
            .lock()
            .expect("fake views lock")
            .get(view.as_str())
            .cloned()
    }
}
