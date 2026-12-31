//! The table itself: the windows of all subjects, the ring of each subject and the rules that tie them (ownership, stacking order,
//! the bound on subjects, the drop of a quiet ring).
//!
//! Pattern: Repository (an in-memory table; every lookup is by subject, so no word reaches another subject's window).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::{BTreeMap, HashMap, HashSet};

use super::limits::CompositorLimits;
use super::ports::Moment;
use super::ring::SubjectRing;
use fs_core_engine::DrawTarget;

use crate::compose::{Composed, MenuState};
use fs_core_compositor_contract::{
    ActorRef, EngineCode, EngineEvent, EngineRefusal, StartView, WindowRef, WindowState, refuse,
};

/// What the engine was given for a window: its surface and the composed scene with the private routes.
#[derive(Debug)]
pub(crate) struct Drawn {
    pub(crate) target: DrawTarget,
    pub(crate) composed: Composed,
    /// An AI acted in this window since it opened: the AI mark stays until the window closes.
    pub(crate) marked: bool,
}

/// One open window: what `WindowState` restores, plus its owner, its start view and its place in the stack.
#[derive(Debug)]
pub(crate) struct Window {
    pub(crate) subject: ActorRef,
    pub(crate) state: WindowState,
    pub(crate) start_view: Option<StartView>,
    /// Higher = nearer the front.
    pub(crate) stacking: u64,
    pub(crate) drawn: Option<Drawn>,
    /// An AI acted in this window since it opened: the AI mark is sticky, set under the lock and never cleared until the window closes.
    pub(crate) marked: bool,
    /// The window-local state of the menu (which lines are open): never persisted, gone with the window.
    pub(crate) menu: MenuState,
    /// The last pointer shape told to the engine and the surface it was told for: told again when the shape changes or the window has a new
    /// surface (a new target starts with the arrow).
    pub(crate) cursor: (Option<fs_core_engine::DrawTarget>, fs_core_engine::Cursor),
}

/// The windows of every subject and the ring of every subject whose ring is kept.
#[derive(Debug, Default)]
pub(crate) struct Table {
    next_stacking: u64,
    pub(crate) windows: BTreeMap<WindowRef, Window>,
    rings: HashMap<ActorRef, SubjectRing>,
    /// Ids handed out by `reserve` whose window is not in the table yet.
    reserved: HashSet<WindowRef>,
}

impl Table {
    /// The number of subjects whose rings are kept.
    pub(crate) fn ring_count(&self) -> usize {
        self.rings.len()
    }

    /// How many windows `subject` has open.
    pub(crate) fn windows_of(&self, subject: &ActorRef) -> usize {
        self.windows
            .values()
            .filter(|w| &w.subject == subject)
            .count()
    }

    /// A read word of `subject` at `now`: marks the subject's ring as alive (when it has one) and drops the quiet rings of others.
    pub(crate) fn touch(&mut self, subject: &ActorRef, now: Moment, limits: &CompositorLimits) {
        if let Some(ring) = self.rings.get_mut(subject) {
            ring.last_word = now;
        }
        self.drop_quiet(subject, now, limits);
    }

    /// A word of `subject` that will publish events: as `touch`, and makes sure the ring exists.
    ///
    /// # Errors
    /// `not-ready` when the subject has no ring yet and the room for rings is full of subjects that are not quiet.
    pub(crate) fn enter(
        &mut self,
        subject: &ActorRef,
        now: Moment,
        limits: &CompositorLimits,
        nonce: &dyn Fn() -> u64,
    ) -> Result<(), EngineRefusal> {
        self.touch(subject, now, limits);
        if !self.rings.contains_key(subject) {
            if self.rings.len() >= limits.subjects() {
                return Err(refuse(EngineCode::NotReady));
            }
            self.rings
                .insert(subject.clone(), SubjectRing::new(now, nonce()));
        }
        Ok(())
    }

    /// Drops the ring of every subject other than `except` that has no open window and has been quiet long enough.
    fn drop_quiet(&mut self, except: &ActorRef, now: Moment, limits: &CompositorLimits) {
        let with_windows: HashSet<&ActorRef> = self.windows.values().map(|w| &w.subject).collect();
        self.rings.retain(|subject, ring| {
            subject == except
                || with_windows.contains(subject)
                || now.since(ring.last_word) < limits.quiet_time()
        });
    }

    pub(crate) fn publish(
        &mut self,
        subject: &ActorRef,
        event: EngineEvent,
        limits: &CompositorLimits,
    ) {
        if let Some(ring) = self.rings.get_mut(subject) {
            ring.publish(event, limits.ring_size());
        }
    }

    pub(crate) fn ring(&self, subject: &ActorRef) -> Option<&SubjectRing> {
        self.rings.get(subject)
    }

    /// Reserves the id of a window of `subject` (the nonce and the sequence of the subject's own ring; never reused). An id that is in the
    /// table OR already reserved is refused with `not-ready` HERE, before anything is read or drawn for it: fail closed, so a repeated
    /// nonce or a bad id source can never make the compositor read the sources or draw for another subject's window id.
    ///
    /// # Errors
    /// `not-ready` for an id that is in the table or reserved, or when the ring can make no valid id.
    ///
    /// # Panics
    /// When the subject has no ring: `enter` always comes first.
    pub(crate) fn reserve(&mut self, subject: &ActorRef) -> Result<WindowRef, EngineRefusal> {
        let id = self
            .rings
            .get_mut(subject)
            .expect("the ring exists: `enter` came first")
            .next_window_id()?;
        let window = WindowRef(id);
        if self.windows.contains_key(&window) || !self.reserved.insert(window) {
            return Err(refuse(EngineCode::NotReady));
        }
        Ok(window)
    }

    /// Gives a reservation back (the window was not opened).
    pub(crate) fn release(&mut self, window: WindowRef) {
        self.reserved.remove(&window);
    }

    /// Adds the reserved window on top of the stack.
    ///
    /// # Errors
    /// `too-many-windows` when the subject already has `limit` windows (a second caller may have been faster); `not-ready` when the id
    /// is already in the table (a nonce collision or a bad id source): fail closed, the window that is there is never replaced.
    pub(crate) fn insert(
        &mut self,
        window: WindowRef,
        subject: ActorRef,
        state: WindowState,
        start_view: Option<StartView>,
        drawn: Drawn,
        limit: usize,
    ) -> Result<(), EngineRefusal> {
        self.reserved.remove(&window);
        if self.windows_of(&subject) >= limit {
            return Err(refuse(EngineCode::TooManyWindows).with_number("limit", limit as u64));
        }
        if self.windows.contains_key(&window) {
            return Err(refuse(EngineCode::NotReady));
        }
        let stacking = self.bring_forward();
        let drawn = Some(drawn);
        self.windows.insert(
            window,
            Window {
                subject,
                state,
                start_view,
                stacking,
                marked: drawn.as_ref().is_some_and(|d| d.marked),
                menu: MenuState::default(),
                cursor: (None, fs_core_engine::Cursor::Default),
                drawn,
            },
        );
        Ok(())
    }

    /// The next place at the front of the stack.
    pub(crate) fn bring_forward(&mut self) -> u64 {
        self.next_stacking += 1;
        self.next_stacking
    }

    /// The window of this subject, or `window-unknown` (the same answer for a window of another subject).
    pub(crate) fn own(
        &mut self,
        subject: &ActorRef,
        window: WindowRef,
    ) -> Result<&mut Window, EngineRefusal> {
        self.windows
            .get_mut(&window)
            .filter(|owned| &owned.subject == subject)
            .ok_or_else(|| refuse(EngineCode::WindowUnknown))
    }
}
