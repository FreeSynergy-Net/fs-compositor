//! A fake [`Engine`]: windows in memory per SUBJECT, one bounded ring of events per subject and the rules of the contract (delegated stamp,
//! no reach across persons, `window-unknown` for another subject's window, `event-gap` for an old cursor, the data of a restored
//! state wins). The stamp is chosen by the view a test takes: [`FakeEngine::as_subject`] or [`FakeEngine::as_plain_starter`].
//!
//! Pattern: Fake (a scripted engine behind the port `Engine`). Written with AI help (Claude Sonnet 5.5).

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard};

use fs_core_value::PersonRef;
use fs_engine_compositor_contract::{
    ActorRef, EVENT_RING_MINIMUM, EngineEvent, RENDER_SIZE_CODE_CEILING, SizeCeiling, WindowRef,
    WindowState,
};

#[derive(Debug)]
pub(crate) struct Owned {
    pub(crate) subject: ActorRef,
    pub(crate) state: WindowState,
}

#[derive(Debug, Default)]
pub(crate) struct State {
    pub(crate) next_id: u128,
    pub(crate) windows: BTreeMap<WindowRef, Owned>,
    pub(crate) rings: HashMap<ActorRef, Ring>,
}

/// The sequence and the bounded ring of ONE subject.
#[derive(Debug, Default)]
pub(crate) struct Ring {
    pub(crate) events: VecDeque<EngineEvent>,
    /// The number of the oldest event still kept (the cursor of the first event of the ring).
    pub(crate) oldest: u64,
}

/// An engine in memory. Clone it freely: all clones and all views share the same windows and events.
#[derive(Clone, Debug)]
pub struct FakeEngine {
    state: Arc<Mutex<State>>,
    pub(crate) ceiling: SizeCeiling,
    ring_size: usize,
}

/// The stamp a view acts with.
#[derive(Clone, Debug)]
pub(crate) enum Stamp {
    Subject(PersonRef),
    PlainStarter,
}

/// The engine as one stamp sees it; it implements [`Engine`].
#[derive(Clone, Debug)]
pub struct FakeView {
    pub(crate) engine: FakeEngine,
    pub(crate) stamp: Stamp,
}

impl Default for FakeEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl FakeEngine {
    /// An engine with the code ceiling for sizes and a ring of [`EVENT_RING_MINIMUM`] events.
    ///
    /// # Panics
    /// Never: the code ceiling is a valid ceiling.
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(State::default())),
            ceiling: SizeCeiling::new(RENDER_SIZE_CODE_CEILING).expect("the code ceiling is valid"),
            ring_size: EVENT_RING_MINIMUM,
        }
    }

    /// With a ring of `size` events; never fewer than [`EVENT_RING_MINIMUM`].
    #[must_use]
    pub fn with_ring(mut self, size: usize) -> Self {
        self.ring_size = size.max(EVENT_RING_MINIMUM);
        self
    }

    /// With a lower ceiling for the size of a picture (data under the code ceiling).
    #[must_use]
    pub fn with_ceiling(mut self, ceiling: SizeCeiling) -> Self {
        self.ceiling = ceiling;
        self
    }

    /// The view of the delegated stamp whose subject is `person`.
    #[must_use]
    pub fn as_subject(&self, person: PersonRef) -> FakeView {
        FakeView {
            engine: self.clone(),
            stamp: Stamp::Subject(person),
        }
    }

    /// The view of the plain stamp of the starter (no subject).
    #[must_use]
    pub fn as_plain_starter(&self) -> FakeView {
        FakeView {
            engine: self.clone(),
            stamp: Stamp::PlainStarter,
        }
    }

    pub(crate) fn lock(&self) -> MutexGuard<'_, State> {
        self.state
            .lock()
            .expect("the fake engine lock is never poisoned")
    }

    pub(crate) fn publish(&self, state: &mut State, subject: &ActorRef, event: EngineEvent) {
        let ring = state.rings.entry(subject.clone()).or_default();
        ring.events.push_back(event);
        while ring.events.len() > self.ring_size {
            ring.events.pop_front();
            ring.oldest += 1;
        }
    }
}
