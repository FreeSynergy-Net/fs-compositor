//! The ports of the window table: who owns descriptions, who decides that a window may open, what time it is, where nonces for ids come from. (The engine and the module link have their own ports: `Drawer` and `ModuleLink`.)
//! Each is a trait with data-only types; the table never reads a registry, a socket or the system clock itself.
//!
//! Pattern: Port (one trait per outside need; a fake of each lives in `fs-engine-compositor-kit`).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::time::Duration;

use fs_core_value::PersonRef;
use fs_engine_compositor_contract::{EngineRefusal, FrontendRef, Target, WindowState};
use fs_engine_compositor_sources::Caller;

use crate::compose::ProgramIdentity;
use crate::description::{Description, Name};

use super::actor::Actor;

/// A point in time as the injected [`Clock`] counts it: milliseconds since a start the clock chooses. Only differences matter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Moment(u64);

impl Moment {
    /// The moment `millis` milliseconds after the start of the clock.
    #[must_use]
    pub fn from_millis(millis: u64) -> Self {
        Self(millis)
    }

    /// The milliseconds since the start of the clock.
    #[must_use]
    pub fn millis(self) -> u64 {
        self.0
    }

    /// How long ago `earlier` was (zero when `earlier` is not earlier).
    #[must_use]
    pub fn since(self, earlier: Moment) -> Duration {
        Duration::from_millis(self.0.saturating_sub(earlier.0))
    }
}

/// A description with the identity of its program, both resolved by the owner of descriptions.
#[derive(Clone, Debug, PartialEq)]
pub struct Resolved {
    /// The description of the frontend.
    pub description: Description,
    /// The program identity the trusted frame shows: resolved from the package identity (the frontend reference), never from the
    /// text of the description.
    pub identity: ProgramIdentity,
}

/// The owner of frontend descriptions (later the object host with the format reader).
///
/// Pattern: Port. The table asks it once per window it opens; a frontend it does not know is `frontend-unknown`. An owner that cannot
/// resolve the program identity refuses (`frontend-unknown`); it never fills the identity in from the text of the description.
pub trait DescriptionSource: Send + Sync {
    /// The description of `frontend`.
    ///
    /// # Errors
    /// `frontend-unknown` when the owner has no description for it, or any refusal of the owner.
    fn description(&self, frontend: &FrontendRef) -> Result<Resolved, EngineRefusal>;
}

/// The door: decides whether a person may have a window in a given state. The only rights check of the table.
///
/// Pattern: Port (Guard). Asked on EVERY open, every restore and every navigation of a window: a state saved yesterday is no
/// right today. Both words take the SUBJECT (the person) and the ACTOR (who acts for the person): the rights of a delegated stamp are
/// the intersection of the two, so the door refuses when either may not. Also asked before every `render`: a picture reads records, so it takes the same rule (no actorless read path).
pub trait Door: Send + Sync {
    /// Whether `subject`, acting through `actor`, may have a window in `state` now.
    ///
    /// # Errors
    /// A refusal of the door; on a restore the table answers `restore-refused` for it.
    fn may_open(
        &self,
        subject: &PersonRef,
        actor: &Actor,
        state: &WindowState,
    ) -> Result<(), EngineRefusal>;

    /// Whether `subject`, acting through `actor`, may read `target` (asked before a picture of it is drawn).
    ///
    /// # Errors
    /// A refusal of the door, answered as given; no picture is drawn then.
    fn may_read(
        &self,
        subject: &PersonRef,
        actor: &Actor,
        target: &Target,
    ) -> Result<(), EngineRefusal>;
}

/// The one clock of the session (an object of its own later): the table never reads the system clock.
///
/// Pattern: Port.
pub trait Clock: Send + Sync {
    /// The time now.
    fn now(&self) -> Moment;
}

/// The source of the nonce that keeps window ids apart: ONE fresh nonce per subject state, so that the ids of a subject say nothing about
/// the activity of other subjects (no shared sequence). Production gives random values; tests give a deterministic counter.
///
/// Pattern: Port.
pub trait NonceSource: Send + Sync {
    /// A nonce never given before by this source.
    fn fresh(&self) -> u64;
}

/// The live views of the person session: the text a named view shows now (a clock reads as a time text, for example). The compositor
/// asks by the name a description binds and knows no object, program or module behind it.
///
/// Pattern: Port (pull). The compositor asks again on every draw, so the rate of a changing view is the rate of the draws a caller makes;
/// no push, no timer and no diff live in the display.
pub trait Views: Send + Sync {
    /// The text the view `view` shows now to `caller` (the person of the window AND the actor of this word, the same caller the forms of
    /// the draw are read for, so the rights of an AI seat apply); `None` when there is no such view or the caller may not read it (the
    /// slot then stays empty, the window still opens).
    ///
    /// Why a slot stays empty without a word: an empty text, a text the display refuses (too long, not displayable) and a view the
    /// caller may not read all give the same result, so a refusal tells nothing about the view; a visible notice or an audit line is a
    /// later row (CHECKLIST card 21).
    ///
    /// Who counts as an AI seat: the real adapter decides by the KIND of the actor (`ActorKind::Ai`), never by a name prefix; the fake
    /// of the kit only looks for the prefix `ai:` because its tests build actors by name.
    ///
    /// Which views are asked: only the views of the FIRST page of a description are read today (the window composes page 0); the views
    /// of another page come with the choice of pages (CHECKLIST card 23).
    fn text(&self, caller: &Caller, view: &Name) -> Option<String>;

    /// The language the texts of the description (the messages with a `lang`) are looked up in for `caller` now; `None` (the default)
    /// keeps the language of the compose settings. Read once per draw, so a language that changes shows at the next draw (and at once in
    /// every window with `StampedView::redraw_all`).
    fn language(&self, _caller: &Caller) -> Option<Name> {
        None
    }
}
