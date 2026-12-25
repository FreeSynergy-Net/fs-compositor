//! The connection to the engine: the compositor opens ONE, with the audience `Compositor`; a scene is checked for that audience
//! (`Scene::check_for`) and only then drawn. The audience is data of the connection, set where the connection is made (the real host
//! takes it from the verified stamp), never from a window or a description.
//!
//! Pattern: Adapter (an `EngineDraw` behind the port [`Drawer`] of the compositor).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::sync::atomic::{AtomicU64, Ordering};

use fs_core_engine_contract::{
    ConnectionAudience, DrawTarget, EngineCapabilities, EngineDraw, Frame, Scene, SceneRefusal,
};

/// The port of the compositor to the engine: what it can draw, a new target per window, one draw call, and forgetting a target.
///
/// Pattern: Port. An implementer checks every scene for the audience of its connection before the engine sees it.
pub trait Drawer: Send + Sync {
    /// What the engine can draw (asked once).
    fn capabilities(&self) -> EngineCapabilities;

    /// A new surface for a window; the target is opaque and belongs to this connection.
    fn open_target(&self) -> DrawTarget;

    /// Draws `scene` on `target`.
    ///
    /// # Errors
    /// Every refusal of `Scene::check_for` and of the engine.
    fn draw(&self, target: DrawTarget, scene: &Scene) -> Result<Frame, SceneRefusal>;

    /// The engine drops everything of `target` (the window is gone).
    fn forget(&self, target: DrawTarget);
}

/// A [`Drawer`] over an `EngineDraw`: one connection with a fixed audience and a counter for targets.
#[derive(Debug)]
pub struct Connection<E> {
    engine: E,
    audience: ConnectionAudience,
    next_target: AtomicU64,
}

impl<E: EngineDraw> Connection<E> {
    /// The connection of the compositor (`audience` is `Compositor` for it; any other audience gets no trusted layer through).
    #[must_use]
    pub fn new(engine: E, audience: ConnectionAudience) -> Self {
        Self {
            engine,
            audience,
            next_target: AtomicU64::new(1),
        }
    }
}

impl<E: EngineDraw + Send + Sync> Drawer for Connection<E> {
    fn capabilities(&self) -> EngineCapabilities {
        self.engine.capabilities()
    }

    fn open_target(&self) -> DrawTarget {
        DrawTarget(self.next_target.fetch_add(1, Ordering::Relaxed))
    }

    fn draw(&self, target: DrawTarget, scene: &Scene) -> Result<Frame, SceneRefusal> {
        self.engine.draw(target, scene.check_for(self.audience)?)
    }

    fn forget(&self, target: DrawTarget) {
        self.engine.forget(target);
    }
}
