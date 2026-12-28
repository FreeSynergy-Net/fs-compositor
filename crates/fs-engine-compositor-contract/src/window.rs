//! The data of a window: what opens it, the state that restores it and the status an engine reports.
//!
//! Pattern: Value objects; the engine produces and consumes them and owns none (the session service keeps the states).
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::ids::{ActorRef, FrontendRef, ScopeRef, StartView, Target, WindowRef};
use crate::size::Size;

/// A position on screen in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Position {
    /// Pixels from the left edge.
    pub x: i32,
    /// Pixels from the top edge.
    pub y: i32,
}

/// Where and how large a new window wants to be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Placement {
    /// The wished position; `None` = the engine chooses.
    pub position: Option<Position>,
    /// The wished size; `None` = the engine chooses.
    pub size: Option<Size>,
}

/// Which data a window shows. A sample window is visibly marked and its writes go to the sample layer only; a restored sample
/// window stays a sample window.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum WindowData {
    /// The real data of the person.
    #[default]
    Real,
    /// Sample data served by the sample start of the object host (the engine builds none).
    Sample,
}

/// Whether an engine accepts words.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EngineReadiness {
    /// The engine is still starting.
    Starting,
    /// The engine accepts words.
    Ready,
    /// The engine is stopping.
    Stopping,
}

/// How a window ended, as the starter turns it into its process exit (data only, no bare integers). It has no default: every
/// caller says the exit, so success is never assumed.
///
/// ```compile_fail
/// let _ = fs_engine_compositor_contract::WindowExit::default();
/// ```
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WindowExit {
    /// Ended as planned (a close by the caller is always this).
    Ok,
    /// Ended because something failed.
    Failed,
    /// Ended because the way it was started was wrong.
    Usage,
    /// Ended because the contract was broken.
    Contract,
}

/// The answer of `close`: the state that restores the window and how it ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Closed {
    /// The state that restores the window.
    pub state: WindowState,
    /// How the window ended; a close by the caller is `Ok`.
    pub exit: WindowExit,
}

/// The state of a window as data of the store: restoring it re-runs the door for the actor (a state of yesterday is no right today).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowState {
    /// The frontend the window shows.
    pub frontend: FrontendRef,
    /// The target it shows.
    pub target: Target,
    /// The scope of the window.
    pub scope: ScopeRef,
    /// Where it is.
    pub position: Position,
    /// How large it is.
    pub size: Size,
    /// Real or sample data; kept so that a restored sample window stays a sample window.
    pub data: WindowData,
}

/// The word `open`: what the engine needs to open one window. The actor is required: there is no way to build this without one.
/// `restore` wins: when a state is given, the start view is ignored; the start view is only for a fresh window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenWindow {
    frontend: FrontendRef,
    actor: ActorRef,
    placement: Option<Placement>,
    restore: Option<WindowState>,
    data: WindowData,
    start_view: Option<StartView>,
}

impl OpenWindow {
    /// A request to open `frontend` for `actor` (the one who acts in this window).
    #[must_use]
    pub fn new(frontend: FrontendRef, actor: ActorRef) -> Self {
        Self {
            frontend,
            actor,
            placement: None,
            restore: None,
            data: WindowData::Real,
            start_view: None,
        }
    }

    /// With a wished placement.
    #[must_use]
    pub fn placed(mut self, placement: Placement) -> Self {
        self.placement = Some(placement);
        self
    }

    /// Bring back a saved window from its state.
    #[must_use]
    pub fn restoring(mut self, state: WindowState) -> Self {
        self.restore = Some(state);
        self
    }

    /// Ask for real or sample data (sample: the object host's sample start serves it, the engine builds none).
    #[must_use]
    pub fn with_data(mut self, data: WindowData) -> Self {
        self.data = data;
        self
    }

    /// A form (and record) to show first; it grants nothing.
    #[must_use]
    pub fn with_start_view(mut self, view: StartView) -> Self {
        self.start_view = Some(view);
        self
    }

    /// The start view, if any.
    #[must_use]
    pub fn start_view(&self) -> Option<&StartView> {
        self.start_view.as_ref()
    }

    /// The frontend to open.
    #[must_use]
    pub fn frontend(&self) -> &FrontendRef {
        &self.frontend
    }

    /// The actor of the window.
    #[must_use]
    pub fn actor(&self) -> &ActorRef {
        &self.actor
    }

    /// The wished placement, if any.
    #[must_use]
    pub fn placement(&self) -> Option<&Placement> {
        self.placement.as_ref()
    }

    /// The state to restore, if any.
    #[must_use]
    pub fn restore(&self) -> Option<&WindowState> {
        self.restore.as_ref()
    }

    /// Whether the window shows real or sample data (sample: marked as such, written to the sample layer only).
    #[must_use]
    pub fn data(&self) -> WindowData {
        self.data
    }
}

/// The kind of an engine behind the contract.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EngineKind {
    /// The engine runs in the process of the caller.
    InProcess,
    /// The engine is its own process behind the connector.
    Remote,
}

/// One open window as `status` reports it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowStatus {
    /// The window.
    pub window: WindowRef,
    /// The frontend it shows.
    pub frontend: FrontendRef,
    /// The one actor of the window.
    pub actor: ActorRef,
    /// Its state.
    pub state: WindowState,
    /// It is working on something now.
    pub busy: bool,
}

/// The word `status`: what the engine reports of itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EngineStatus {
    /// Whether the engine accepts words.
    pub readiness: EngineReadiness,
    /// The engines behind this contract.
    pub engines: Vec<EngineKind>,
    /// The open windows.
    pub windows: Vec<WindowStatus>,
}
