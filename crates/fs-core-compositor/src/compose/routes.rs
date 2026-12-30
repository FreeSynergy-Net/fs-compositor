//! The private routes of a composed window: which record, source and command an opaque node stands for. They never leave the
//! compositor; the scene holds only the node ids.
//!
//! Pattern: Value objects (a route per node, one map per window).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::{HashMap, HashSet};

use fs_core_engine::{NodeId, Scene};
use fs_core_value::Reference;
use fs_object_shortcut::Shortcut;

use super::note::ComposeNote;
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
    /// The word of the shell a standard line stands for (no source behind the command).
    pub(crate) shell: Option<super::shell_words::ShellWord>,
}

/// The place a node of a list that does not fit scrolls, and how far it can scroll (the index of the first item of the last page).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Scroll {
    pub(crate) place: ElementId,
    pub(crate) last_first: usize,
}

/// The head of a column of a table that a press sorts by: the place of the table and the field of the column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Head {
    pub(crate) place: ElementId,
    pub(crate) field: String,
    /// The head cell in the window: left, top, width, height.
    pub(crate) rect: (i32, i32, u32, u32),
}

/// How far a pointer may be from the line of a divider and still hold it.
const DIVIDER_BAND: i32 = 4;

/// What a divider moves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum DividerKind {
    /// The boundary after the part `index` of the `split` frame at `place`; `lengths` are the lengths of all parts now, `first` is the
    /// start of the first part.
    Split {
        place: ElementId,
        index: usize,
        lengths: Vec<u32>,
        first: i32,
    },
    /// The side of a `list-detail` page; `origin` is its left edge, `most` the widest it may be.
    Side { origin: i32, most: u32 },
}

/// A divider between two panes that a pointer can hold and move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Divider {
    pub(crate) kind: DividerKind,
    pub(crate) along_x: bool,
    /// The position of the divider line along the axis.
    pub(crate) line: i32,
    /// Where the line stands across the axis: start and length.
    pub(crate) cross: (i32, u32),
    /// The least length of a part.
    pub(crate) least: u32,
}

/// What a moved divider makes of the window-local state of the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resized {
    /// The lengths (as shares) of the parts of the `split` frame at this place.
    Split(ElementId, Vec<u32>),
    /// The width of the side of a `list-detail` page.
    Side(u32),
}

/// What compose collects next to the scene, privately: the maps from an opaque node to what it stands for.
#[derive(Debug, Default)]
pub(crate) struct Indexes {
    pub(crate) routes: HashMap<NodeId, Route>,
    pub(crate) openers: HashMap<NodeId, Vec<ElementId>>,
    pub(crate) menu_nodes: HashSet<NodeId>,
    pub(crate) shortcuts: HashMap<Shortcut, Route>,
    pub(crate) focusables: HashMap<NodeId, ElementId>,
    pub(crate) focus_order: Vec<ElementId>,
    pub(crate) items: HashMap<NodeId, Reference>,
    pub(crate) scrolls: HashMap<NodeId, Scroll>,
    pub(crate) heads: HashMap<NodeId, Head>,
    pub(crate) dividers: Vec<Divider>,
    pub(crate) notes: Vec<ComposeNote>,
}

/// A composed window: the scene (what the engine gets) and the private routes (what only the compositor keeps).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Composed {
    scene: Scene,
    routes: HashMap<NodeId, Route>,
    openers: HashMap<NodeId, Vec<ElementId>>,
    menu_nodes: HashSet<NodeId>,
    shortcuts: HashMap<Shortcut, Route>,
    focusables: HashMap<NodeId, ElementId>,
    focus_order: Vec<ElementId>,
    items: HashMap<NodeId, Reference>,
    scrolls: HashMap<NodeId, Scroll>,
    heads: HashMap<NodeId, Head>,
    dividers: Vec<Divider>,
    notes: Vec<ComposeNote>,
}

impl Composed {
    pub(crate) fn new(scene: Scene, indexes: Indexes) -> Self {
        Self {
            scene,
            routes: indexes.routes,
            openers: indexes.openers,
            menu_nodes: indexes.menu_nodes,
            shortcuts: indexes.shortcuts,
            focusables: indexes.focusables,
            focus_order: indexes.focus_order,
            items: indexes.items,
            scrolls: indexes.scrolls,
            heads: indexes.heads,
            dividers: indexes.dividers,
            notes: indexes.notes,
        }
    }

    /// The path of the menu line a node opens or closes (a line with lines below it), if it is one.
    pub(crate) fn opener(&self, node: NodeId) -> Option<&[ElementId]> {
        self.openers.get(&node).map(Vec::as_slice)
    }

    /// The place a node of a list scrolls (the list node or one of its items), if that list does not fit.
    pub(crate) fn scroll(&self, node: NodeId) -> Option<&Scroll> {
        self.scrolls.get(&node)
    }

    /// What a press on `node` sorts by: the place of the table and the choice that follows from the choice `now` of each table (the first press
    /// on a head sorts ascending, the next on the same head the other way round); none when the node is no head of a column.
    #[must_use]
    pub fn sort_for_press(
        &self,
        node: NodeId,
        now: &std::collections::BTreeMap<ElementId, super::menu::SortChoice>,
    ) -> Option<(ElementId, super::menu::SortChoice)> {
        let head = self.heads.get(&node)?;
        let choice = super::menu::SortChoice::after_press(now.get(&head.place), &head.field);
        Some((head.place.clone(), choice))
    }

    /// The head of a column that stands at this point of the window (the pointer is on it), if there is one.
    #[must_use]
    pub fn head_at(&self, point: fs_core_engine::Point) -> Option<NodeId> {
        self.heads.iter().find_map(|(node, head)| {
            let (x, y, width, height) = head.rect;
            let inside = point.x >= x
                && point.y >= y
                && i64::from(point.x) < i64::from(x) + i64::from(width)
                && i64::from(point.y) < i64::from(y) + i64::from(height);
            inside.then_some(*node)
        })
    }

    /// The divider (its number in this window) that a pointer at this point holds: the point is within a few pixels of its line.
    #[must_use]
    pub fn divider_at(&self, point: fs_core_engine::Point) -> Option<usize> {
        self.dividers.iter().position(|divider| {
            let (along, across) = if divider.along_x {
                (point.x, point.y)
            } else {
                (point.y, point.x)
            };
            let (start, length) = divider.cross;
            (along - divider.line).abs() <= DIVIDER_BAND
                && across >= start
                && i64::from(across) < i64::from(start) + i64::from(length)
        })
    }

    /// What the window-local state becomes when the divider `index` is dragged to `point`: the parts keep at least their least length, the sum of
    /// the two parts around the divider stays. None when there is no such divider or nothing changes.
    #[must_use]
    pub fn resized(&self, index: usize, point: fs_core_engine::Point) -> Option<Resized> {
        let divider = self.dividers.get(index)?;
        let at = if divider.along_x { point.x } else { point.y };
        match &divider.kind {
            DividerKind::Side { origin, most } => {
                let width = (i64::from(at) - i64::from(*origin)).clamp(
                    i64::from(divider.least),
                    i64::from((*most).max(divider.least)),
                );
                let width = u32::try_from(width).unwrap_or(divider.least);
                (i64::from(width) != i64::from(divider.line) - i64::from(*origin))
                    .then_some(Resized::Side(width))
            }
            DividerKind::Split {
                place,
                index,
                lengths,
                first,
            } => {
                let before: i64 = lengths[..*index].iter().map(|n| i64::from(*n)).sum();
                let start = i64::from(*first) + before;
                let pair = i64::from(lengths[*index]) + i64::from(lengths[*index + 1]);
                let least = i64::from(divider.least).min(pair / 2);
                let one = (i64::from(at) - start).clamp(least, pair - least);
                let mut next = lengths.clone();
                next[*index] = u32::try_from(one).unwrap_or(divider.least);
                next[*index + 1] = u32::try_from(pair - one).unwrap_or(divider.least);
                (&next != lengths).then(|| Resized::Split(place.clone(), next))
            }
        }
    }

    /// How many nodes are heads of columns (a diagnostic, like [`Composed::route_count`]).
    #[must_use]
    pub fn head_count(&self) -> usize {
        self.heads.len()
    }

    /// The record an item node shows (a press on it selects it), if it is an item with a record.
    pub(crate) fn item_record(&self, node: NodeId) -> Option<&Reference> {
        self.items.get(&node)
    }

    /// Whether the scene shows an item of this record: only a record that is drawn can be acted on by a line that needs a selection.
    pub(crate) fn draws(&self, record: &Reference) -> bool {
        self.items.values().any(|shown| shown == record)
    }

    /// The place a node stands for when a press on it gives it the focus (a node of a typing block), if it is one.
    pub(crate) fn focusable(&self, node: NodeId) -> Option<&ElementId> {
        self.focusables.get(&node)
    }

    /// The place Tab (or Shift+Tab when `backwards`) moves the focus to from `current`: the next place that takes the focus in the order
    /// of the description, wrapping round; with no focus yet, the first (the last backwards). None when no place takes the focus.
    pub(crate) fn next_focus(
        &self,
        current: Option<&ElementId>,
        backwards: bool,
    ) -> Option<&ElementId> {
        let count = self.focus_order.len();
        if count == 0 {
            return None;
        }
        let at = current.and_then(|c| self.focus_order.iter().position(|e| e == c));
        let index = match (at, backwards) {
            (None, false) => 0,
            (None, true) => count - 1,
            (Some(i), false) => (i + 1) % count,
            (Some(i), true) => (i + count - 1) % count,
        };
        self.focus_order.get(index)
    }

    /// The route of a window shortcut (the key gesture of the engine, by name), whether the menu is open or not.
    pub(crate) fn shortcut(&self, key: &str) -> Option<&Route> {
        super::keys::shortcut_of_gesture(key).and_then(|shortcut| self.shortcuts.get(&shortcut))
    }

    /// Whether the node belongs to the menu (the bar or one of its entries).
    pub(crate) fn is_menu(&self, node: NodeId) -> bool {
        self.menu_nodes.contains(&node)
    }

    /// What compose left out (an entry of the menu bar with no room), next to the scene; empty when nothing was left out.
    #[must_use]
    pub fn notes(&self) -> &[ComposeNote] {
        &self.notes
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
