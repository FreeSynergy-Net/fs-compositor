//! The seven words of the contract on the table: `open`, `open_target`, `render`, `raise`, `close`, `status` and `events`, each
//! answered for the subject of the stamp only. Ports are called before the table is locked; a refused word changes nothing.
//!
//! Pattern: Port implementation (`Engine`); the rules are the ones of the contract docs and of the kit's `FakeEngine`.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_contract::{
    Closed, Engine, EngineCode, EngineEvent, EngineKind, EngineReadiness, EngineRefusal,
    EngineStatus, EventBatch, EventCursor, LookRef, OpenWindow, Picture, PictureFormat, ScopeRef,
    Size, Target, WindowData, WindowExit, WindowRef, WindowStatus, refuse,
};

use super::compositor::Ports;
use super::compositor::StampedView;
use super::present::Commit;
use fs_core_engine::FrameFormat;

use super::connection::Drawer;
use super::ports::{Clock, DescriptionSource, Door, NonceSource};
use super::ring::SubjectRing;

impl<P: Ports> Engine for StampedView<P> {
    fn open(&self, request: OpenWindow) -> Result<WindowRef, EngineRefusal> {
        let subject = self.subject()?;
        if &subject != request.actor() {
            return Err(refuse(EngineCode::ActorMismatch));
        }
        if let Some(restored) = request.restore() {
            // The saved state wins over everything of the request, its data too; the start view is for a fresh window only.
            // The door is asked again, and a state of yesterday is no right today.
            let state = restored.clone();
            self.within_ceiling(state.size)?;
            self.compositor
                .shared
                .descriptions
                .description(&state.frontend)?;
            let (_, actor) = self.parts()?;
            self.compositor
                .shared
                .door
                .may_open(&subject.0, &actor, &state)
                .map_err(|_| refuse(EngineCode::RestoreRefused))?;
            return self.open_state(state, None, &subject);
        }
        let (target, start_view) = match request.start_view() {
            Some(view) => (
                Target {
                    kind: view.form.clone(),
                    record: view.record,
                    frontend: Some(request.frontend().clone()),
                    program: None,
                },
                Some(view.clone()),
            ),
            None => (Target::of_kind(request.frontend().0.clone()), None),
        };
        let placement = request.placement();
        let state = self.fresh_state(
            request.frontend().clone(),
            target,
            placement.and_then(|p| p.position),
            placement.and_then(|p| p.size),
            request.data(),
        )?;
        self.admit(&subject, &state)?;
        self.open_state(state, start_view, &subject)
    }

    fn open_target(
        &self,
        window: Option<WindowRef>,
        target: Target,
    ) -> Result<WindowRef, EngineRefusal> {
        let subject = self.subject()?;
        let shared = &self.compositor.shared;
        let Some(window) = window else {
            let Some(frontend) = target.frontend.clone() else {
                return Err(refuse(EngineCode::TargetUnknown));
            };
            let state = self.fresh_state(frontend, target, None, None, WindowData::Real)?;
            self.admit(&subject, &state)?;
            return self.open_state(state, None, &subject);
        };
        // The window is looked up first, so a window of another subject answers `window-unknown` before anything else.
        let (mut moved, surface, marked) = {
            let mut table = self.compositor.lock();
            table.touch(&subject, shared.clock.now(), &shared.limits);
            let owned = table.own(&subject, window)?;
            (
                owned.state.clone(),
                owned.drawn.as_ref().map(|d| d.target),
                owned.marked,
            )
        };
        if let Some(frontend) = target.frontend.clone()
            && frontend != moved.frontend
        {
            moved.scope = ScopeRef(frontend.0.clone());
            moved.frontend = frontend;
        }
        moved.target = target;
        self.admit(&subject, &moved)?;
        let (_, actor) = self.parts()?;
        let (drawn, _) = self.present(window, &moved, &actor, surface, marked)?;
        self.store_drawn(
            &subject,
            &actor,
            window,
            &moved,
            drawn,
            Commit::Moved(moved.clone()),
        )?;
        Ok(window)
    }

    fn render(&self, target: Target, size: Size, _look: LookRef) -> Result<Picture, EngineRefusal> {
        let (subject, actor) = self.parts()?;
        let shared = &self.compositor.shared;
        self.within_ceiling(size)?;
        shared.door.may_read(&subject.0, &actor, &target)?;
        let Some(frontend) = target.frontend.clone() else {
            return Err(refuse(EngineCode::TargetUnknown));
        };
        let state = self.fresh_state(frontend, target, None, Some(size), WindowData::Real)?;
        let now = shared.clock.now();
        let window = {
            let mut table = self.compositor.lock();
            table.enter(&subject, now, &shared.limits, &|| shared.ids.fresh())?;
            table.reserve(&subject)?
        };
        let frame = self.present_once(window, &state, &actor);
        self.compositor.lock().release(window);
        let frame = frame?;
        let format = match frame.format {
            FrameFormat::JpegXl => PictureFormat::JpegXl,
            FrameFormat::Png => PictureFormat::Png,
            // a frame of character cells (a terminal engine) is no picture, and a format the engine adds later is not known here
            _ => return Err(refuse(EngineCode::ComposeFailed)),
        };
        Ok(Picture {
            format,
            size,
            bytes: frame.bytes,
        })
    }

    fn raise(&self, window: WindowRef) -> Result<(), EngineRefusal> {
        let (subject, actor) = self.parts()?;
        let shared = &self.compositor.shared;
        let (state, surface, marked) = {
            let mut table = self.compositor.lock();
            table.touch(&subject, shared.clock.now(), &shared.limits);
            let owned = table.own(&subject, window)?;
            (
                owned.state.clone(),
                owned.drawn.as_ref().map(|d| d.target),
                owned.marked,
            )
        };
        let (drawn, _) = self.present(window, &state, &actor, surface, marked)?;
        self.store_drawn(&subject, &actor, window, &state, drawn, Commit::Raised)?;
        Ok(())
    }

    fn close(&self, window: WindowRef) -> Result<Closed, EngineRefusal> {
        let subject = self.subject()?;
        let shared = &self.compositor.shared;
        let mut table = self.compositor.lock();
        table.touch(&subject, shared.clock.now(), &shared.limits);
        let state = table.own(&subject, window)?.state.clone();
        let removed = table.windows.remove(&window);
        if let Some(drawn) = removed.and_then(|w| w.drawn) {
            shared.draw.forget(drawn.target);
        }
        let event = EngineEvent::WindowClosed {
            window,
            state: state.clone(),
            exit: WindowExit::Ok,
        };
        table.publish(&subject, event, &shared.limits);
        Ok(Closed {
            state,
            exit: WindowExit::Ok,
        })
    }

    /// The windows of the subject, back to front; the plain stamp sees none.
    fn status(&self) -> EngineStatus {
        let windows = match self.subject() {
            Ok(subject) => {
                let shared = &self.compositor.shared;
                let mut table = self.compositor.lock();
                table.touch(&subject, shared.clock.now(), &shared.limits);
                let mut own: Vec<_> = table
                    .windows
                    .iter()
                    .filter(|(_, window)| window.subject == subject)
                    .collect();
                own.sort_by_key(|(_, window)| window.stacking);
                own.into_iter()
                    .map(|(id, window)| WindowStatus {
                        window: *id,
                        frontend: window.state.frontend.clone(),
                        actor: window.subject.clone(),
                        state: window.state.clone(),
                        busy: false,
                    })
                    .collect()
            }
            Err(_) => Vec::new(),
        };
        EngineStatus {
            readiness: EngineReadiness::Ready,
            engines: vec![EngineKind::InProcess],
            windows,
        }
    }

    fn events(&self, since: EventCursor) -> Result<EventBatch, EngineRefusal> {
        let subject = self.subject()?;
        let shared = &self.compositor.shared;
        let now = shared.clock.now();
        let mut table = self.compositor.lock();
        table.touch(&subject, now, &shared.limits);
        match table.ring(&subject) {
            Some(ring) => ring.since(since),
            None => SubjectRing::new(now, 0).since(since),
        }
    }
}
