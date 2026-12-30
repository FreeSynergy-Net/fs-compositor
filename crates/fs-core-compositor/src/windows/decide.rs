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
use crate::compose::{Composed, HeadGesture, LayoutChange, Resized, SortChoice};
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
    /// The pointer on a column head: what it holds now and what that made (a new layout, a sort).
    Head(Box<HeadStep>),
    /// A divider moved (what the state becomes, when it changes) and the divider the pointer holds from now on (none after the release).
    Resize(Option<Resized>, Option<usize>),
    /// The request to hand off, whether the menu closes after it, and the record a press on an item selects.
    Hand(Box<ActionRequest>, bool, Option<Reference>),
}

/// What one step of the pointer on a column head comes to.
pub(super) struct HeadStep {
    /// What the pointer holds on a head from now on (none after the release).
    pub(super) gesture: Option<HeadGesture>,
    /// The layout the step made (a column resized or moved).
    pub(super) change: Option<LayoutChange>,
    /// Whether the host is told the new layout (the release), not only the window drawn with it (the moves).
    pub(super) emit: bool,
    /// The sort a click on a head made.
    pub(super) sort: Option<(ElementId, SortChoice)>,
    /// The pointer lost the window (the focus went) while it held a head or a divider: what the drag changed is given back, nothing is told.
    pub(super) abort: bool,
}

/// The window-local facts an input is decided with.
pub(super) struct Local<'a> {
    pub(super) open: &'a [ElementId],
    pub(super) focus: Option<&'a ElementId>,
    pub(super) selection: Option<&'a Reference>,
    pub(super) sort: &'a std::collections::BTreeMap<ElementId, SortChoice>,
    pub(super) drag: Option<usize>,
    pub(super) head: Option<&'a HeadGesture>,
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

/// The part of a drag that moves a head before a release counts as a click: a few pixels.
const CLICK_SLOP: i32 = 4;

fn step(gesture: Option<HeadGesture>) -> Next {
    Next::Head(Box::new(HeadStep {
        gesture,
        change: None,
        emit: false,
        sort: None,
        abort: false,
    }))
}

/// What a pointer gesture comes to over the composed window by its position alone: a press on a divider takes hold of it, the moves and the
/// release that follow drag it; a press on a column head takes hold of the head (a release without a move sorts, a drag of its border resizes the
/// column, a drag of the head moves it). None when the gesture is none of these (the node the engine found decides). The compositor does this
/// itself, so that it never depends on the engine finding the nodes of a slot list.
pub(super) fn pointer_next(
    composed: &Composed,
    gesture: &Gesture,
    local: &Local<'_>,
) -> Option<Next> {
    let grab = |index: usize, point: Point, release: bool| {
        Next::Resize(composed.resized(index, point), (!release).then_some(index))
    };
    if matches!(gesture, Gesture::FocusOut) && (local.head.is_some() || local.drag.is_some()) {
        // the pointer was lost mid-drag: the drag ends here, and what it changed but never told the host is given back
        return Some(if local.drag.is_some() {
            Next::Resize(None, None)
        } else {
            Next::Head(Box::new(HeadStep {
                gesture: None,
                change: None,
                emit: false,
                sort: None,
                abort: true,
            }))
        });
    }
    if let Some(index) = local.drag {
        return match gesture {
            Gesture::Move(point) => Some(grab(index, *point, false)),
            Gesture::Release(point) => Some(grab(index, *point, true)),
            _ => None,
        };
    }
    match gesture {
        Gesture::Press(point) => {
            if let Some(index) = composed.divider_at(*point) {
                return Some(grab(index, *point, false));
            }
            let hit = composed.head_hit(*point)?;
            if !composed.can_change(&hit.place) {
                let choice = SortChoice::after_press(local.sort.get(&hit.place), &hit.field);
                return Some(Next::Sort(hit.place, choice));
            }
            Some(step(Some(if hit.border {
                HeadGesture::Resize {
                    place: hit.place,
                    field: hit.field,
                    left: hit.left,
                }
            } else {
                HeadGesture::Click {
                    place: hit.place,
                    field: hit.field,
                    start: *point,
                }
            })))
        }
        Gesture::Move(point) => local.head.map(|held| head_move(composed, held, *point)),
        Gesture::Release(point) => local
            .head
            .map(|held| head_release(composed, held, *point, local)),
        _ => None,
    }
}

/// The pointer moved while it holds a head.
fn head_move(composed: &Composed, held: &HeadGesture, point: Point) -> Next {
    match held {
        HeadGesture::Resize { place, field, left } => {
            let pixels = u32::try_from(point.x.saturating_sub(*left).max(0)).unwrap_or(0);
            Next::Head(Box::new(HeadStep {
                gesture: Some(held.clone()),
                change: composed.resized_layout(place, field, pixels),
                emit: false,
                sort: None,
                abort: false,
            }))
        }
        HeadGesture::Click {
            place,
            field,
            start,
        } if (point.x - start.x).abs() >= CLICK_SLOP || (point.y - start.y).abs() >= CLICK_SLOP => {
            step(Some(HeadGesture::Reorder {
                place: place.clone(),
                field: field.clone(),
            }))
        }
        _ => step(Some(held.clone())),
    }
}

/// The pointer went up while it holds a head: a click sorts, a resize and a move end and tell the host the new layout.
fn head_release(composed: &Composed, held: &HeadGesture, point: Point, local: &Local<'_>) -> Next {
    let mut done = HeadStep {
        gesture: None,
        change: None,
        emit: true,
        sort: None,
        abort: false,
    };
    match held {
        HeadGesture::Click { place, field, .. } => {
            let choice = SortChoice::after_press(local.sort.get(place), field);
            done.sort = Some((place.clone(), choice));
        }
        HeadGesture::Resize { place, field, left } => {
            let pixels = u32::try_from(point.x.saturating_sub(*left).max(0)).unwrap_or(0);
            done.change = composed.resized_layout(place, field, pixels);
        }
        HeadGesture::Reorder { place, field } => {
            done.change = composed.reordered_layout(place, field, point);
        }
    }
    Next::Head(Box::new(done))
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
