//! What one input comes to: the pure decision over the composed window and the window-local facts (open lines, focus, selection, scroll),
//! made under the lock of the table and done after it by `input`. A press opens or closes a line, gives or takes the focus, selects an
//! item or hands off the route of the node; a key is a window shortcut or moves the focus; a wheel step scrolls a list.
//!
//! Pattern: Command hand-off (the decision builds the request; the compositor decides nothing about the action itself).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_contract::WindowRef;
use fs_core_engine::{BlockName, Gesture, Node, NodeId, Point, Scene};
use fs_core_value::Reference;

use super::action::{ActionRequest, ActionTarget};
use crate::compose::{Composed, Resized, SortChoice};
use crate::description::ElementId;

/// What one input comes to, decided under the lock and done after it.
pub(super) enum Next {
    Nothing,
    Open(Vec<ElementId>),
    Focus(Option<ElementId>),
    /// A press on an item with a record that no action handles: it is selected.
    Select(Reference),
    /// A line that needs a selection was pressed while the selected record is no longer drawn: nothing is handed off, the selection goes.
    Deselect,
    /// A list scrolls: its place and the first item shown.
    Scroll(ElementId, usize),
    /// A table is sorted by a column: its place and the choice.
    Sort(ElementId, SortChoice),
    /// A divider moved (what the state becomes, when it changes) and the divider the pointer holds from now on (none after the release).
    Resize(Option<Resized>, Option<usize>),
    /// The request to hand off, whether the menu closes after it, and the record a press on an item selects.
    Hand(Box<ActionRequest>, bool, Option<Reference>),
}

/// The window-local facts an input is decided with.
pub(super) struct Local<'a> {
    pub(super) open: &'a [ElementId],
    pub(super) focus: Option<&'a ElementId>,
    pub(super) selection: Option<&'a Reference>,
    pub(super) sort: &'a std::collections::BTreeMap<ElementId, SortChoice>,
    pub(super) drag: Option<usize>,
    pub(super) window: WindowRef,
}

/// The hand-off of a route: its condition is checked again against the selection of the window (it may have gone since the draw), and a
/// command that needs a selection acts on the selected record, but only while that record is an item of the scene that is drawn now: a
/// selection of a record the person no longer sees hands off nothing and is dropped.
fn hand(
    route: &crate::compose::Route,
    composed: &Composed,
    local: &Local<'_>,
    select: Option<Reference>,
) -> Next {
    if route.needs_selection {
        match local.selection {
            None => return Next::Nothing,
            Some(record) if !composed.draws(record) => return Next::Deselect,
            Some(_) => {}
        }
    }
    let record = if route.needs_selection {
        local.selection.cloned()
    } else {
        route.record.clone()
    };
    Next::Hand(
        Box::new(ActionRequest {
            window: local.window,
            target: match &route.shell {
                Some(word) => ActionTarget::Word {
                    module: word.module().clone(),
                    word: word.clone(),
                },
                None => ActionTarget::Command {
                    source: route.source,
                    command: route.command.clone(),
                },
            },
            record,
            params: Vec::new(),
            confirm: route.confirm,
        }),
        !local.open.is_empty(),
        select,
    )
}

/// A scroll step over a node of a list that does not fit: `vertical` > 0 moves down (the first shown item grows by that many, never past
/// the last page), < 0 moves up (never before the first item).
pub(super) fn scroll_next(
    composed: &Composed,
    node: NodeId,
    vertical: i32,
    now: &std::collections::BTreeMap<ElementId, usize>,
) -> Next {
    let Some(scroll) = composed.scroll(node) else {
        return Next::Nothing;
    };
    let current = now
        .get(&scroll.place)
        .copied()
        .unwrap_or(0)
        .min(scroll.last_first);
    let step = usize::try_from(vertical.unsigned_abs()).unwrap_or(usize::MAX);
    let first = if vertical >= 0 {
        current.saturating_add(step).min(scroll.last_first)
    } else {
        current.saturating_sub(step)
    };
    Next::Scroll(scroll.place.clone(), first)
}

/// What a press on `node` comes to: it opens or closes a line, closes an open menu (a press outside is consumed), gives or takes the
/// focus, selects an item, or hands off the route of the node.
pub(super) fn press_next(composed: &Composed, node: NodeId, local: &Local<'_>) -> Next {
    let menu_open = !local.open.is_empty();
    if let Some(path) = composed.opener(node) {
        // a press on the line that is open closes it (and what is below it); otherwise it opens that path
        if local.open == path {
            Next::Open(path[..path.len() - 1].to_vec())
        } else {
            Next::Open(path.to_vec())
        }
    } else if menu_open && !composed.is_menu(node) {
        // a press outside the menu closes it and is consumed: it never reaches the place under the menu
        Next::Open(Vec::new())
    } else if let Some(place) = composed.focusable(node) {
        // a press on a node of a typing block gives it the focus
        Next::Focus(Some(place.clone()))
    } else if let Some((place, choice)) = composed.sort_for_press(node, local.sort) {
        // a press on the head of a column sorts the table by it: the first press ascending, the next on the same head the other way round
        Next::Sort(place, choice)
    } else if let Some(route) = composed.route(node) {
        // a press on an item also selects it (after the hand-off)
        hand(route, composed, local, composed.item_record(node).cloned())
    } else if let Some(record) = composed.item_record(node) {
        Next::Select(record.clone())
    } else if local.focus.is_some() && !composed.is_menu(node) {
        // a press on something that cannot take the focus takes it away
        Next::Focus(None)
    } else {
        Next::Nothing
    }
}

/// What a pointer gesture comes to over the composed window by its position alone: a press on a divider takes hold of it, the moves and the
/// release that follow drag it, and a press on the head of a column sorts the table. None when the gesture is none of these (the node the
/// engine found decides). The compositor does this itself, so that it never depends on the engine finding the nodes of a slot list.
pub(super) fn pointer_next(
    composed: &Composed,
    gesture: &Gesture,
    local: &Local<'_>,
) -> Option<Next> {
    let grab = |index: usize, point: Point, release: bool| {
        Next::Resize(composed.resized(index, point), (!release).then_some(index))
    };
    match gesture {
        Gesture::Press(point) => {
            if let Some(index) = composed.divider_at(*point) {
                return Some(grab(index, *point, false));
            }
            let head = composed.head_at(*point)?;
            composed
                .sort_for_press(head, local.sort)
                .map(|(place, choice)| Next::Sort(place, choice))
        }
        Gesture::Move(point) => local.drag.map(|index| grab(index, *point, false)),
        Gesture::Release(point) => local.drag.map(|index| grab(index, *point, true)),
        _ => None,
    }
}

/// A key nobody typed with: a window shortcut when a menu line has it, else Tab and Shift+Tab move the focus.
pub(super) fn key_next(composed: &Composed, key: &str, local: &Local<'_>) -> Next {
    if key == "tab" || key == "shift-tab" {
        return composed
            .next_focus(local.focus, key == "shift-tab")
            .map_or(Next::Nothing, |place| Next::Focus(Some(place.clone())));
    }
    composed
        .shortcut(key)
        .map_or(Next::Nothing, |route| hand(route, composed, local, None))
}

/// The block of the node with this id in the scene.
pub(super) fn block_of(scene: &Scene, node: NodeId) -> Option<BlockName> {
    fn find(from: &Node, node: NodeId) -> Option<BlockName> {
        if from.id == node {
            return Some(from.block.clone());
        }
        from.children.iter().find_map(|child| find(child, node))
    }
    find(&scene.root, node)
}
