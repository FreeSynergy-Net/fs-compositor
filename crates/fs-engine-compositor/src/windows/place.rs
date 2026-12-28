//! The helpers behind the words that open a window: the ceiling of sizes, the state of a fresh window, the admission (known frontend,
//! door) and the insertion into the table; and the one extra read word `start_view`.
//!
//! Pattern: Template steps of `open` (each helper is one step; the words in `words` only order them).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_engine_compositor_contract::{
    ActorRef, EngineCode, EngineEvent, EngineRefusal, FrontendRef, Position, ScopeRef, Size,
    StartView, Target, WindowData, WindowRef, WindowState, refuse,
};

use super::compositor::{Ports, StampedView};
use super::connection::Drawer;
use super::ports::{Clock, DescriptionSource, Door, NonceSource};

impl<P: Ports> StampedView<P> {
    /// A side above the ceiling of the table is `size-too-large`.
    pub(super) fn within_ceiling(&self, size: Size) -> Result<Size, EngineRefusal> {
        let ceiling = self.compositor.shared.limits.ceiling();
        Size::new(size.width(), size.height(), ceiling).map(|_| size)
    }

    /// The state of a fresh window of `frontend` showing `target`.
    pub(super) fn fresh_state(
        &self,
        frontend: FrontendRef,
        target: Target,
        position: Option<Position>,
        size: Option<Size>,
        data: WindowData,
    ) -> Result<WindowState, EngineRefusal> {
        let limits = &self.compositor.shared.limits;
        let size = if let Some(size) = size {
            self.within_ceiling(size)?
        } else {
            let (width, height) = limits.default_window();
            Size::new(width, height, limits.ceiling())?
        };
        Ok(WindowState {
            scope: ScopeRef(frontend.0.clone()),
            frontend,
            target,
            position: position.unwrap_or(Position { x: 0, y: 0 }),
            size,
            data,
        })
    }

    /// The frontend must be known and the door must allow the state; both are asked before the table is locked.
    pub(super) fn admit(
        &self,
        subject: &ActorRef,
        state: &WindowState,
    ) -> Result<(), EngineRefusal> {
        let shared = &self.compositor.shared;
        shared.descriptions.description(&state.frontend)?;
        let (_, actor) = self.parts()?;
        shared.door.may_open(&subject.0, &actor, state)
    }

    pub(super) fn open_state(
        &self,
        state: WindowState,
        start_view: Option<StartView>,
        subject: &ActorRef,
    ) -> Result<WindowRef, EngineRefusal> {
        let shared = &self.compositor.shared;
        let (_, actor) = self.parts()?;
        let now = shared.clock.now();
        let limit = shared.limits.windows();
        let window = {
            let mut table = self.compositor.lock();
            if table.windows_of(subject) >= limit {
                return Err(refuse(EngineCode::TooManyWindows).with_number("limit", limit as u64));
            }
            table.enter(subject, now, &shared.limits, &|| shared.ids.fresh())?;
            table.reserve(subject)?
        };
        let (drawn, _) = match self.present(window, &state, &actor, None, false) {
            Ok(presented) => presented,
            Err(refusal) => {
                self.compositor.lock().release(window);
                return Err(refusal);
            }
        };
        let surface = drawn.target;
        let mut table = self.compositor.lock();
        if let Err(refusal) = table.insert(
            window,
            subject.clone(),
            state.clone(),
            start_view,
            drawn,
            limit,
        ) {
            shared.draw.forget(surface);
            return Err(refusal);
        }
        let event = EngineEvent::WindowOpened { window, state };
        table.publish(subject, event, &shared.limits);
        Ok(window)
    }

    /// The form (and record) the window of this subject was opened with, `None` for a restored window or one opened without a start
    /// view. The compose part shows it first; it grants nothing (the door decides what the person may see).
    ///
    /// # Errors
    /// `delegation-required` for the plain stamp, `window-unknown` for a window that is not this subject's.
    pub fn start_view(&self, window: WindowRef) -> Result<Option<StartView>, EngineRefusal> {
        let subject = self.subject()?;
        let shared = &self.compositor.shared;
        let mut table = self.compositor.lock();
        table.touch(&subject, shared.clock.now(), &shared.limits);
        Ok(table.own(&subject, window)?.start_view.clone())
    }
}
