//! Fakes of the engine side of the compositor: a draw engine wrapper that says which blocks it can draw and records every draw and
//! every forget by target, and an action sink that records the requests it was handed.
//!
//! Pattern: Fake (a recording stand-in behind a port). Written with AI help (Claude Sonnet 5.5).

use std::sync::{Arc, Mutex};

use fs_core_compositor::windows::{ActionAnswer, ActionRequest, ActionSink, ActionTarget, Actor};
use fs_core_compositor_contract::EngineRefusal;
use fs_core_engine::{
    BlockName, CheckedScene, ClipText, ConnectionAudience, Cursor, DrawTarget, EngineCapabilities,
    EngineDraw, Frame, NodeId, SceneEvent, SceneRefusal, SetText, TrustedEvent,
};
use fs_core_value::PersonRef;

/// What a [`RecordingDraw`] saw: the targets drawn on (in order) and the targets forgotten (in order).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DrawLog {
    /// The target of every draw call.
    pub drawn: Vec<DrawTarget>,
    /// The target of every forget call.
    pub forgotten: Vec<DrawTarget>,
}

/// An engine wrapper: it lists the given blocks as its capabilities (the plain fake lists none) and records draws and forgets by target.
/// Clones share the log.
#[derive(Clone, Debug)]
pub struct RecordingDraw<E> {
    inner: E,
    blocks: Vec<BlockName>,
    log: Arc<Mutex<DrawLog>>,
    hook: Arc<Mutex<Option<Hook>>>,
    fit: Arc<Mutex<Option<u32>>>,
}

/// A closure that runs once at the start of the next draw call (see [`RecordingDraw::before_next_draw`]).
struct Hook(Box<dyn FnOnce() + Send>);

impl std::fmt::Debug for Hook {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Hook")
    }
}

impl<E: EngineDraw> RecordingDraw<E> {
    /// Wraps `inner`; the engine reports `blocks` as the blocks it can draw.
    #[must_use]
    pub fn new(inner: E, blocks: Vec<BlockName>) -> Self {
        Self {
            inner,
            blocks,
            log: Arc::default(),
            hook: Arc::default(),
            fit: Arc::default(),
        }
    }

    /// What the engine answers when asked how wide a column fits (none: it cannot measure, the default). Clones share the answer.
    ///
    /// # Panics
    /// Never: the lock of the fake is not held across a panic.
    pub fn answer_fit_width(&self, pixels: Option<u32>) {
        *self.fit.lock().expect("the fit lock") = pixels;
    }

    /// Runs `action` once at the START of the next draw call, before the engine is asked (a test uses it to make another word run
    /// while a draw is in flight, to force a race deterministically). The hook is taken out first, so a draw made by the action itself
    /// does not run it again.
    ///
    /// # Panics
    /// Never: the lock of the fake is not held across a panic.
    pub fn before_next_draw(&self, action: impl FnOnce() + Send + 'static) {
        *self.hook.lock().expect("the hook lock") = Some(Hook(Box::new(action)));
    }

    /// What was drawn and forgotten so far.
    ///
    /// # Panics
    /// Never: the lock of the fake is not held across a panic.
    #[must_use]
    pub fn log(&self) -> DrawLog {
        self.log.lock().expect("the draw log lock").clone()
    }
}

impl<E: EngineDraw> EngineDraw for RecordingDraw<E> {
    fn capabilities(&self) -> EngineCapabilities {
        EngineCapabilities {
            blocks: self.blocks.clone(),
            ..self.inner.capabilities()
        }
    }

    fn draw(&self, target: DrawTarget, scene: CheckedScene<'_>) -> Result<Frame, SceneRefusal> {
        let hook = self.hook.lock().expect("the hook lock").take();
        if let Some(hook) = hook {
            (hook.0)();
        }
        self.log
            .lock()
            .expect("the draw log lock")
            .drawn
            .push(target);
        self.inner.draw(target, scene)
    }

    fn deliver_client(&self, target: DrawTarget) -> Vec<SceneEvent> {
        self.inner.deliver_client(target)
    }

    fn deliver_trusted(
        &self,
        target: DrawTarget,
        audience: ConnectionAudience,
    ) -> Result<Vec<TrustedEvent>, SceneRefusal> {
        self.inner.deliver_trusted(target, audience)
    }

    fn set_text(
        &self,
        target: DrawTarget,
        node: NodeId,
        text: SetText,
    ) -> Result<(), SceneRefusal> {
        self.inner.set_text(target, node, text)
    }

    fn set_cursor(&self, target: DrawTarget, cursor: Cursor) {
        self.inner.set_cursor(target, cursor);
    }

    fn fit_width(&self, _target: DrawTarget, _node: NodeId, _column: u32) -> Option<u32> {
        *self.fit.lock().expect("the fit lock")
    }

    fn set_clipboard(&self, target: DrawTarget, text: ClipText) -> Result<(), SceneRefusal> {
        self.inner.set_clipboard(target, text)
    }

    fn forget(&self, target: DrawTarget) {
        self.log
            .lock()
            .expect("the draw log lock")
            .forgotten
            .push(target);
        self.inner.forget(target);
    }
}

/// One hand-off as the fake sink recorded it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HandedOff {
    /// The subject of the stamp.
    pub subject: PersonRef,
    /// The actor of the stamp.
    pub actor: Actor,
    /// The request.
    pub request: ActionRequest,
}

/// An action sink that records every request. Clones share the record.
#[derive(Clone, Debug, Default)]
pub struct FakeActionSink {
    handed: Arc<Mutex<Vec<HandedOff>>>,
}

impl FakeActionSink {
    /// A sink that has been handed nothing.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The requests handed over so far, in order.
    ///
    /// # Panics
    /// Never: the lock of the fake is not held across a panic.
    #[must_use]
    pub fn handed(&self) -> Vec<HandedOff> {
        self.handed.lock().expect("the sink lock").clone()
    }
}

impl ActionSink for FakeActionSink {
    fn hand_off(
        &self,
        subject: &PersonRef,
        actor: &Actor,
        request: ActionRequest,
    ) -> Result<ActionAnswer, EngineRefusal> {
        // the fake answers the word `app.quit` of the shell with a close of the window, like the real sink of a program would
        let answer = match &request.target {
            ActionTarget::Word { word, .. } if word.word().as_str() == "app.quit" => {
                ActionAnswer::CloseWindow
            }
            _ => ActionAnswer::Done,
        };
        self.handed.lock().expect("the sink lock").push(HandedOff {
            subject: subject.clone(),
            actor: actor.clone(),
            request,
        });
        Ok(answer)
    }
}
