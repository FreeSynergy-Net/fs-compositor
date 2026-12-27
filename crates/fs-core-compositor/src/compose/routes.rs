//! The private routes of a composed window: which record, source and command an opaque node stands for. They never leave the
//! compositor; the scene holds only the node ids.
//!
//! Pattern: Value objects (a route per node, one map per window).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::{HashMap, HashSet};

use fs_core_engine_contract::{NodeId, Scene};
use fs_core_value::Reference;

use crate::description::{CommandName, ElementId};

/// What a press on a node means: a command of a source, on a record when the node shows one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Route {
    pub(crate) source: u32,
    pub(crate) record: Option<Reference>,
    pub(crate) command: CommandName,
    pub(crate) confirm: bool,
    /// The line is only valid while something is selected: checked again when the press arrives.
    pub(crate) needs_selection: bool,
}

/// A composed window: the scene (what the engine gets) and the private routes (what only the compositor keeps).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Composed {
    scene: Scene,
    routes: HashMap<NodeId, Route>,
    openers: HashMap<NodeId, Vec<ElementId>>,
    menu_nodes: HashSet<NodeId>,
    shortcuts: HashMap<String, Route>,
    focusables: HashMap<NodeId, ElementId>,
}

impl Composed {
    pub(crate) fn new(
        scene: Scene,
        routes: HashMap<NodeId, Route>,
        openers: HashMap<NodeId, Vec<ElementId>>,
        menu_nodes: HashSet<NodeId>,
        shortcuts: HashMap<String, Route>,
        focusables: HashMap<NodeId, ElementId>,
    ) -> Self {
        Self {
            scene,
            routes,
            openers,
            menu_nodes,
            shortcuts,
            focusables,
        }
    }

    /// The path of the menu line a node opens or closes (a line with lines below it), if it is one.
    pub(crate) fn opener(&self, node: NodeId) -> Option<&[ElementId]> {
        self.openers.get(&node).map(Vec::as_slice)
    }

    /// The place a node stands for when a press on it gives it the focus (a node of a typing block), if it is one.
    pub(crate) fn focusable(&self, node: NodeId) -> Option<&ElementId> {
        self.focusables.get(&node)
    }

    /// The route of a window shortcut (a normalized key combination), whether the menu is open or not.
    pub(crate) fn shortcut(&self, key: &str) -> Option<&Route> {
        self.shortcuts.get(key)
    }

    /// Whether the node belongs to the menu (the bar or one of its entries).
    pub(crate) fn is_menu(&self, node: NodeId) -> bool {
        self.menu_nodes.contains(&node)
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
