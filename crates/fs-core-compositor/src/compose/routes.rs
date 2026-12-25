//! The private routes of a composed window: which record, source and command an opaque node stands for. They never leave the
//! compositor; the scene holds only the node ids.
//!
//! Pattern: Value objects (a route per node, one map per window).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::HashMap;

use fs_core_engine_contract::{NodeId, Scene};
use fs_core_value::Reference;

use crate::description::CommandName;

/// What a press on a node means: a command of a source, on a record when the node shows one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Route {
    pub(crate) source: u32,
    pub(crate) record: Option<Reference>,
    pub(crate) command: CommandName,
    pub(crate) confirm: bool,
}

/// A composed window: the scene (what the engine gets) and the private routes (what only the compositor keeps).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Composed {
    scene: Scene,
    routes: HashMap<NodeId, Route>,
}

impl Composed {
    pub(crate) fn new(scene: Scene, routes: HashMap<NodeId, Route>) -> Self {
        Self { scene, routes }
    }

    /// The scene of the window.
    #[must_use]
    pub fn scene(&self) -> &Scene {
        &self.scene
    }

    /// How many nodes have a route (a diagnostic; the routes themselves stay private).
    #[must_use]
    pub fn route_count(&self) -> usize {
        self.routes.len()
    }

    pub(crate) fn route(&self, node: NodeId) -> Option<&Route> {
        self.routes.get(&node)
    }
}
