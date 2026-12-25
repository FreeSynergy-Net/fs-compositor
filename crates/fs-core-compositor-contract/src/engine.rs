//! The trait `Engine`: the six words and the polled events.
//!
//! Pattern: Port. The proof of the actor travels on the connection as a DELEGATED stamp: its SUBJECT is the person, its actor the
//! starter, and the rights of a window are the intersection of both. Checks are the job of the engine, not of these types.
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::event::{EventBatch, EventCursor};
use crate::ids::{LookRef, Target, WindowRef};
use crate::picture::Picture;
use crate::refusal::EngineRefusal;
use crate::size::Size;
use crate::window::{Closed, EngineStatus, OpenWindow};

/// The one entry contract of the display. Data only: no word to act, no word to undo.
///
/// # Subject and stamp
/// 1. `OpenWindow::actor` must equal the SUBJECT of the delegated stamp, else `actor-mismatch`. A plain stamp of the starter
///    alone opens no window for a person: `delegation-required`.
/// 2. `ActorRef` holds a `PersonRef`: only a person owns a window, never an engine or a service identity.
/// 3. `open_target(None, ..)` and `render` take the subject as their actor and run as the actor of the stamp (the starter), with the
///    same intersection of rights; there is no actorless read path.
/// 4. Reach across persons: `status` and `events` answer ONLY the windows of the subject of the stamp. `raise`, `close` and
///    `open_target` on a window of another subject answer `window-unknown`, the same as for a window that does not exist, so
///    the existence of a window never leaks.
///
/// # Guarantees
/// 1. A refusal is a code, never a sentence; a refused word changes nothing.
/// 2. `events` never loses an event silently: each subject has one sequence and one bounded ring of its own, and a cursor older
///    than that ring answers `event-gap`, which depends only on the subject's own rate, never on the activity of others; a caller that always polls from
///    the `next` of the last batch never sees a gap by mistake.
pub trait Engine: Send + Sync {
    /// Opens a window for `request.actor()` (or restores one from `request.restore()`).
    ///
    /// # Errors
    /// A refusal of the engine, such as `actor-mismatch`, `frontend-unknown`, `restore-refused`, `too-many-windows` (the subject's bound on open windows) or `compose-failed`.
    fn open(&self, request: OpenWindow) -> Result<WindowRef, EngineRefusal>;

    /// Opens `target` in the given window, or in a new one when `window` is `None`. Navigating a window to a target of ANOTHER
    /// frontend changes the frontend and the scope of that window; it opens no second window.
    ///
    /// # Errors
    /// A refusal of the engine, such as `window-unknown` (also for a window of another subject), `target-unknown`,
    /// `delegation-required`, `actor-mismatch`, `too-many-windows` (a new window beyond the bound) or `compose-failed`.
    fn open_target(
        &self,
        window: Option<WindowRef>,
        target: Target,
    ) -> Result<WindowRef, EngineRefusal>;

    /// Draws `target` off screen at `size` with `look` and answers with the picture (no window).
    ///
    /// # Errors
    /// A refusal of the engine, such as `target-unknown` or `actor-mismatch`, or the refusal of the door when the subject may not read
    /// the target (no picture is drawn then).
    fn render(&self, target: Target, size: Size, look: LookRef) -> Result<Picture, EngineRefusal>;

    /// Brings a window to the front (the window is composed and drawn again).
    ///
    /// # Errors
    /// `window-unknown`, or `compose-failed` when the window cannot be drawn again.
    fn raise(&self, window: WindowRef) -> Result<(), EngineRefusal>;

    /// Closes a window and answers with the state that restores it and how it ended (a close by the caller is `WindowExit::Ok`).
    ///
    /// # Errors
    /// `window-unknown`.
    fn close(&self, window: WindowRef) -> Result<Closed, EngineRefusal>;

    /// What the engine reports of itself and the windows of the subject of the stamp only.
    fn status(&self) -> EngineStatus;

    /// The events since `since`, oldest first, from a bounded ring; only events of windows of the subject of the stamp. The batch
    /// names `next`, the cursor to poll from next time; the cursor counts only the subject's own events (one sequence and one ring per subject).
    ///
    /// # Errors
    /// `event-gap` when `since` is older than the ring keeps.
    fn events(&self, since: EventCursor) -> Result<EventBatch, EngineRefusal>;
}
