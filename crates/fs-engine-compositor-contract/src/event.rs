//! The events of an engine: published on the bus, polled with a cursor over a bounded ring PER SUBJECT while the engine is in process.
//!
//! Pattern: Observer (pull form: a cursor over a bounded ring; an old cursor is an `EventGap`, never a silent loss).
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::ids::{Target, WindowRef};
use crate::window::{WindowExit, WindowState};

/// The least number of events a ring keeps (data may ask for more, never fewer).
pub const EVENT_RING_MINIMUM: usize = 64;

/// A position in the stream of events. The first event has number 0; `next` is what the caller passes the next time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EventCursor(u64);

impl EventCursor {
    /// The cursor of the very first event.
    #[must_use]
    pub fn first() -> Self {
        Self(0)
    }

    /// The cursor at event number `number` (a cursor read from the wire).
    #[must_use]
    pub fn at(number: u64) -> Self {
        Self(number)
    }

    /// The event number this cursor points at.
    #[must_use]
    pub fn number(self) -> u64 {
        self.0
    }

    /// The cursor after `count` more events.
    #[must_use]
    pub fn after(self, count: u64) -> Self {
        Self(self.0.saturating_add(count))
    }
}

/// The answer of `events`: the events of the subject since the cursor, and where to poll from next time.
///
/// Every subject has ONE sequence and ONE bounded ring of its own: the cursor counts only the subject's own events, so the activity
/// of other persons never moves it, never leaks through it and never evicts the subject's events (`event-gap` depends only on the
/// subject's own rate). The caller always polls from `next`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventBatch {
    /// The events of the subject, oldest first.
    pub events: Vec<EngineEvent>,
    /// The cursor to poll from next time (after the newest event of the subject's ring at the moment of the poll).
    pub next: EventCursor,
}

/// Something that happened in a window, published by the engine.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EngineEvent {
    /// A window opened; the state is what restores it.
    WindowOpened {
        /// The window.
        window: WindowRef,
        /// Its state at opening.
        state: WindowState,
    },
    /// A window closed (by the person, or ended with a failure).
    WindowClosed {
        /// The window.
        window: WindowRef,
        /// The state that restores it.
        state: WindowState,
        /// How it ended.
        exit: WindowExit,
    },
    /// A window moved or changed its size.
    WindowMoved {
        /// The window.
        window: WindowRef,
        /// Its new state.
        state: WindowState,
    },
    /// A window wants another window for a target (the person followed a link).
    WindowWantsTarget {
        /// The window that asks.
        window: WindowRef,
        /// The target to open.
        target: Target,
    },
}
