//! The stamp-bound view of the [`FakeEngine`](crate::fake_engine::FakeEngine): the six words and the events with the rules of the
//! contract.
//!
//! Pattern: Fake. Written with AI help (Claude Sonnet 5.5).

use fs_core_value::ObjectId;
use fs_engine_compositor_contract::{
    ActorRef, Closed, Engine, EngineCode, EngineEvent, EngineKind, EngineReadiness, EngineRefusal,
    EngineStatus, EventBatch, EventCursor, LookRef, OpenWindow, Picture, PictureFormat, Position,
    ScopeRef, Size, Target, WindowData, WindowExit, WindowRef, WindowState, WindowStatus, refuse,
};

use crate::fake_engine::{FakeView, Owned, Ring, Stamp, State};

/// The fixed bytes of every picture the fake draws (a tiny stand-in, not a real image).
pub const FAKE_PICTURE_BYTES: [u8; 4] = [0x46, 0x41, 0x4b, 0x45];

impl FakeView {
    fn subject(&self) -> Result<ActorRef, EngineRefusal> {
        match &self.stamp {
            Stamp::Subject(person) => Ok(ActorRef(person.clone())),
            Stamp::PlainStarter => Err(refuse(EngineCode::DelegationRequired)),
        }
    }

    fn fresh_state(&self, request: &OpenWindow) -> Result<WindowState, EngineRefusal> {
        let target = match request.start_view() {
            Some(view) => Target {
                kind: view.form.clone(),
                record: view.record,
                frontend: Some(request.frontend().clone()),
                program: None,
            },
            None => Target::of_kind(request.frontend().0.clone()),
        };
        let placement = request.placement();
        Ok(WindowState {
            frontend: request.frontend().clone(),
            target,
            scope: ScopeRef(request.frontend().0.clone()),
            position: placement
                .and_then(|p| p.position)
                .unwrap_or(Position { x: 0, y: 0 }),
            size: match placement.and_then(|p| p.size) {
                Some(size) => size,
                None => Size::new(800, 600, self.engine.ceiling)?,
            },
            data: request.data(),
        })
    }

    fn insert(&self, state: &mut State, subject: ActorRef, window_state: WindowState) -> WindowRef {
        state.next_id += 1;
        let window = WindowRef(window_id(state.next_id));
        let event = EngineEvent::WindowOpened {
            window,
            state: window_state.clone(),
        };
        self.engine.publish(state, &subject, event);
        state.windows.insert(
            window,
            Owned {
                subject,
                state: window_state,
            },
        );
        window
    }

    /// The window of this subject, or `window-unknown` (the same answer for a window of another subject).
    fn own<'a>(
        state: &'a mut State,
        subject: &ActorRef,
        window: WindowRef,
    ) -> Result<&'a mut Owned, EngineRefusal> {
        state
            .windows
            .get_mut(&window)
            .filter(|owned| &owned.subject == subject)
            .ok_or_else(|| refuse(EngineCode::WindowUnknown))
    }
}

impl Engine for FakeView {
    fn open(&self, request: OpenWindow) -> Result<WindowRef, EngineRefusal> {
        let subject = self.subject()?;
        if &subject != request.actor() {
            return Err(refuse(EngineCode::ActorMismatch));
        }
        // A restored state wins over everything else of the request, its data too (a sample window stays a sample window).
        let window_state = match request.restore() {
            Some(restored) => restored.clone(),
            None => self.fresh_state(&request)?,
        };
        let mut state = self.engine.lock();
        Ok(self.insert(&mut state, subject, window_state))
    }

    fn open_target(
        &self,
        window: Option<WindowRef>,
        target: Target,
    ) -> Result<WindowRef, EngineRefusal> {
        let subject = self.subject()?;
        let mut state = self.engine.lock();
        let Some(window) = window else {
            let Some(frontend) = target.frontend.clone() else {
                return Err(refuse(EngineCode::TargetUnknown));
            };
            let size = Size::new(800, 600, self.engine.ceiling)?;
            let window_state = WindowState {
                frontend: frontend.clone(),
                target,
                scope: ScopeRef(frontend.0),
                position: Position { x: 0, y: 0 },
                size,
                data: WindowData::Real,
            };
            return Ok(self.insert(&mut state, subject, window_state));
        };
        let owned = Self::own(&mut state, &subject, window)?;
        owned.state.target = target;
        let moved = EngineEvent::WindowMoved {
            window,
            state: owned.state.clone(),
        };
        self.engine.publish(&mut state, &subject, moved);
        Ok(window)
    }

    fn render(
        &self,
        _target: Target,
        size: Size,
        _look: LookRef,
    ) -> Result<Picture, EngineRefusal> {
        self.subject()?;
        if size.width() > self.engine.ceiling.side() || size.height() > self.engine.ceiling.side() {
            return Err(refuse(EngineCode::SizeTooLarge));
        }
        Ok(Picture {
            format: PictureFormat::default(),
            size,
            bytes: FAKE_PICTURE_BYTES.to_vec(),
        })
    }

    fn raise(&self, window: WindowRef) -> Result<(), EngineRefusal> {
        let subject = self.subject()?;
        let mut state = self.engine.lock();
        Self::own(&mut state, &subject, window).map(|_| ())
    }

    fn close(&self, window: WindowRef) -> Result<Closed, EngineRefusal> {
        let subject = self.subject()?;
        let mut state = self.engine.lock();
        let window_state = Self::own(&mut state, &subject, window)?.state.clone();
        state.windows.remove(&window);
        let event = EngineEvent::WindowClosed {
            window,
            state: window_state.clone(),
            exit: WindowExit::Ok,
        };
        self.engine.publish(&mut state, &subject, event);
        Ok(Closed {
            state: window_state,
            exit: WindowExit::Ok,
        })
    }

    fn status(&self) -> EngineStatus {
        let windows = match self.subject() {
            Ok(subject) => self
                .engine
                .lock()
                .windows
                .iter()
                .filter(|(_, owned)| owned.subject == subject)
                .map(|(window, owned)| WindowStatus {
                    window: *window,
                    frontend: owned.state.frontend.clone(),
                    actor: owned.subject.clone(),
                    state: owned.state.clone(),
                    busy: false,
                })
                .collect(),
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
        let state = self.engine.lock();
        let empty = Ring::default();
        let ring = state.rings.get(&subject).unwrap_or(&empty);
        let newest = ring.oldest + ring.events.len() as u64;
        if since.number() < ring.oldest {
            return Err(refuse(EngineCode::EventGap)
                .with_number("since", since.number())
                .with_number("oldest", ring.oldest));
        }
        if since.number() > newest {
            return Err(refuse(EngineCode::EventCursorBad)
                .with_number("since", since.number())
                .with_number("newest", newest));
        }
        let skip = usize::try_from(since.number() - ring.oldest).unwrap_or(usize::MAX);
        let events = ring.events.iter().skip(skip).cloned().collect();
        Ok(EventBatch {
            events,
            next: EventCursor::at(newest),
        })
    }
}

/// The id of the `number`-th window of the fake: a UUID of version 7 and variant 10 whose last bytes are the number.
fn window_id(number: u128) -> ObjectId {
    let mut bytes = number.to_be_bytes();
    bytes[6] = 0x70;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    ObjectId::from_bytes(bytes).expect("a version 7 id that is not nil")
}
