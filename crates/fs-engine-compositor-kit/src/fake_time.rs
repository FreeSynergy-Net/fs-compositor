//! The fakes of time and ids for the window table: a clock that only moves when a test says so and a deterministic nonce source.
//!
//! Pattern: Fake (a scripted answer behind a port). Written with AI help (Claude Sonnet 5.5).

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use fs_engine_compositor::windows::{Clock, Moment, NonceSource};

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
