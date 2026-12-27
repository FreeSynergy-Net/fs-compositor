//! Input into a window: the compositor routes a raw input against the scene of the window (`route_input`), turns a press on a node with a
//! command into an [`ActionRequest`] (through the private routes) and hands it to the sink; an input of the trusted layer is the
//! compositor's own. Input is per window: a window of another subject is `window-unknown`, so a press can never reach the node of
//! another window.
//!
//! Pattern: Command hand-off (the compositor decides nothing about the action; the workflow host does).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_contract::{EngineCode, EngineRefusal, WindowRef, refuse};
use fs_core_engine_contract::{
    BlockName, Gesture, Node, NodeId, RawInput, Routed, Scene, SceneEvent, route_input,
};

use super::action::ActionSink;
use super::action::{ActionAnswer, ActionRequest, ActionTarget, CompositorEvent, InputOutcome};
use super::actor::{Actor, ActorKind};
use super::compositor::{Ports, StampedView};
use super::ports::Clock;
use super::present::Commit;
use fs_core_value::Reference;

use fs_core_compositor_contract::Engine;

use crate::compose::{Composed, gesture_name, typing_takes};
use crate::description::ElementId;

impl<P: Ports> StampedView<P> {
    /// A word of an AI actor on a window that does not carry the AI mark yet draws the window again WITH the mark, before anything else
    /// happens (so an action of the AI never comes from an unmarked window). The mark stays until the window closes.
    fn mark_for_ai(
        &self,
        subject: &fs_core_compositor_contract::ActorRef,
        actor: &Actor,
        window: WindowRef,
    ) -> Result<(), EngineRefusal> {
        let shared = &self.compositor.shared;
        let (state, surface, marked) = {
            let mut table = self.compositor.lock();
            table.touch(subject, shared.clock.now(), &shared.limits);
            let owned = table.own(subject, window)?;
            (
                owned.state.clone(),
                owned.drawn.as_ref().map(|d| d.target),
                owned.marked,
            )
        };
        if actor.kind() != ActorKind::Ai || marked {
            return Ok(());
        }
        let (drawn, _) = self.present(window, &state, actor, surface, true)?;
        self.store_drawn(subject, actor, window, &state, drawn, Commit::Keep)
    }

    /// The open lines of the menu of `window` become `open` (window-local state), and the window is drawn again; nothing happens when the
    /// state is the same.
    fn set_menu(
        &self,
        subject: &fs_core_compositor_contract::ActorRef,
        actor: &Actor,
        window: WindowRef,
        open: Vec<ElementId>,
    ) -> Result<(), EngineRefusal> {
        let (state, surface, marked) = {
            let mut table = self.compositor.lock();
            let owned = table.own(subject, window)?;
            if owned.menu.open == open {
                return Ok(());
            }
            owned.menu.open = open;
            (
                owned.state.clone(),
                owned.drawn.as_ref().map(|d| d.target),
                owned.marked,
            )
        };
        let (drawn, _) = self.present(window, &state, actor, surface, marked)?;
        self.store_drawn(subject, actor, window, &state, drawn, Commit::Keep)
    }

    /// The place that has the focus in `window` becomes `focus`, and the window is drawn again; nothing happens when it is the same.
    /// The record that is selected in `window` becomes `selection`, and the window is drawn again (the item carries the state `Selected`,
    /// the lines that need a selection are enabled); nothing happens when it is the same.
    fn set_selection(
        &self,
        subject: &fs_core_compositor_contract::ActorRef,
        actor: &Actor,
        window: WindowRef,
        selection: Option<Reference>,
    ) -> Result<(), EngineRefusal> {
        let (state, surface, marked) = {
            let mut table = self.compositor.lock();
            let owned = table.own(subject, window)?;
            if owned.menu.selection == selection {
                return Ok(());
            }
            owned.menu.selected = selection.is_some();
            owned.menu.selection = selection;
            (
                owned.state.clone(),
                owned.drawn.as_ref().map(|d| d.target),
                owned.marked,
            )
        };
        let (drawn, _) = self.present(window, &state, actor, surface, marked)?;
        self.store_drawn(subject, actor, window, &state, drawn, Commit::Keep)
    }

    /// The list at `place` shows from the item `first`, and the window is drawn again; nothing happens when it is the same.
    fn set_scroll(
        &self,
        subject: &fs_core_compositor_contract::ActorRef,
        actor: &Actor,
        window: WindowRef,
        place: ElementId,
        first: usize,
    ) -> Result<(), EngineRefusal> {
        let (state, surface, marked) = {
            let mut table = self.compositor.lock();
            let owned = table.own(subject, window)?;
            if owned.menu.scroll.get(&place).copied().unwrap_or(0) == first {
                return Ok(());
            }
            owned.menu.scroll.insert(place, first);
            (
                owned.state.clone(),
                owned.drawn.as_ref().map(|d| d.target),
                owned.marked,
            )
        };
        let (drawn, _) = self.present(window, &state, actor, surface, marked)?;
        self.store_drawn(subject, actor, window, &state, drawn, Commit::Keep)
    }

    fn set_focus(
        &self,
        subject: &fs_core_compositor_contract::ActorRef,
        actor: &Actor,
        window: WindowRef,
        focus: Option<ElementId>,
    ) -> Result<(), EngineRefusal> {
        let (state, surface, marked) = {
            let mut table = self.compositor.lock();
            let owned = table.own(subject, window)?;
            if owned.menu.focus == focus {
                return Ok(());
            }
            owned.menu.focus = focus;
            (
                owned.state.clone(),
                owned.drawn.as_ref().map(|d| d.target),
                owned.marked,
            )
        };
        let (drawn, _) = self.present(window, &state, actor, surface, marked)?;
        self.store_drawn(subject, actor, window, &state, drawn, Commit::Keep)
    }

    /// One raw input into `window`.
    ///
    /// A press on a line that has lines below it opens or closes them; a press on a command line hands off its command and closes the
    /// menu; a press elsewhere, Escape and the loss of the focus close an open menu (the press is consumed). A press on a line of a closed
    /// submenu cannot happen: that line has no node.
    ///
    /// # Errors
    /// `delegation-required` for the plain stamp, `window-unknown` for a window that is not this subject's, and what the sink refuses.
    pub fn input(&self, window: WindowRef, raw: RawInput) -> Result<InputOutcome, EngineRefusal> {
        let (subject, actor) = self.parts()?;
        let shared = &self.compositor.shared;
        self.mark_for_ai(&subject, &actor, window)?;
        let next = {
            let mut table = self.compositor.lock();
            table.touch(&subject, shared.clock.now(), &shared.limits);
            let owned = table.own(&subject, window)?;
            let menu_open = !owned.menu.open.is_empty();
            let open_now = owned.menu.open.clone();
            let focus_now = owned.menu.focus.clone();
            let selection_now = owned.menu.selection.clone();
            let scroll_now = owned.menu.scroll.clone();
            let drawn = owned
                .drawn
                .as_ref()
                .ok_or_else(|| refuse(EngineCode::WindowUnknown))?;
            let press = matches!(raw.gesture, Gesture::Press(_));
            let gesture_key = match &raw.gesture {
                // the automatic repeats of a held key are no shortcut: a destroying shortcut fires on the first press only
                Gesture::Key { key, repeat: false } => gesture_name(key.as_str()),
                _ => None,
            };
            let local = Local {
                open: &open_now,
                focus: focus_now.as_ref(),
                selection: selection_now.as_ref(),
                window,
            };
            let closes = matches!(&raw.gesture, Gesture::FocusOut)
                || matches!(&raw.gesture, Gesture::Key { key, .. } if key.as_str() == "escape");
            if menu_open && closes {
                Next::Open(Vec::new())
            } else {
                match route_input(drawn.composed.scene(), raw) {
                    Routed::Trusted(event) => {
                        return Ok(InputOutcome::Trusted(CompositorEvent::Trusted {
                            window,
                            event,
                        }));
                    }
                    Routed::Client(event) if press => {
                        press_next(&drawn.composed, event.node, &local)
                    }
                    // A key goes to the focused node first; a focused typing node takes the keys it types with, every other key (and a
                    // key with no focused node at all) is a window shortcut when a menu line has it.
                    Routed::Client(SceneEvent {
                        node,
                        gesture: Gesture::Key { key, repeat },
                    }) => {
                        let key = gesture_name(key.as_str()).unwrap_or_default();
                        let typing = block_of(drawn.composed.scene(), node)
                            .is_some_and(|block| shared.settings.typing_blocks.contains(&block));
                        if (typing && typing_takes(&key)) || repeat {
                            Next::Nothing
                        } else {
                            key_next(&drawn.composed, &key, &local)
                        }
                    }
                    Routed::Dropped => gesture_key
                        .map_or(Next::Nothing, |key| key_next(&drawn.composed, &key, &local)),
                    Routed::Client(SceneEvent {
                        node,
                        gesture: Gesture::Scroll { vertical, .. },
                    }) => scroll_next(&drawn.composed, node, vertical, &scroll_now),
                    Routed::Client(_) => Next::Nothing,
                }
            }
        };
        match next {
            Next::Nothing => Ok(InputOutcome::Ignored),
            Next::Open(open) => {
                self.set_menu(&subject, &actor, window, open)?;
                Ok(InputOutcome::Ignored)
            }
            Next::Focus(place) => {
                self.set_focus(&subject, &actor, window, place)?;
                Ok(InputOutcome::Ignored)
            }
            Next::Scroll(place, first) => {
                self.set_scroll(&subject, &actor, window, place, first)?;
                Ok(InputOutcome::Ignored)
            }
            Next::Deselect => {
                self.set_selection(&subject, &actor, window, None)?;
                Ok(InputOutcome::Ignored)
            }
            Next::Select(record) => {
                self.set_selection(&subject, &actor, window, Some(record))?;
                Ok(InputOutcome::Ignored)
            }
            Next::Hand(request, close_menu, select) => {
                // the window closes only when the sink's answer says so
                if shared.sink.hand_off(&subject.0, &actor, request.clone())?
                    == ActionAnswer::CloseWindow
                {
                    self.close(window)?;
                    return Ok(InputOutcome::HandedOff(request));
                }
                if close_menu {
                    self.set_menu(&subject, &actor, window, Vec::new())?;
                }
                if let Some(record) = select {
                    self.set_selection(&subject, &actor, window, Some(record))?;
                }
                Ok(InputOutcome::HandedOff(request))
            }
        }
    }
}

/// What one input comes to, decided under the lock and done after it.
enum Next {
    Nothing,
    Open(Vec<ElementId>),
    Focus(Option<ElementId>),
    /// A press on an item with a record that no action handles: it is selected.
    Select(Reference),
    /// A line that needs a selection was pressed while the selected record is no longer drawn: nothing is handed off, the selection goes.
    Deselect,
    /// A list scrolls: its place and the first item shown.
    Scroll(ElementId, usize),
    /// The request to hand off, whether the menu closes after it, and the record a press on an item selects.
    Hand(ActionRequest, bool, Option<Reference>),
}

/// The window-local facts an input is decided with.
struct Local<'a> {
    open: &'a [ElementId],
    focus: Option<&'a ElementId>,
    selection: Option<&'a Reference>,
    window: WindowRef,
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
        ActionRequest {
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
        },
        !local.open.is_empty(),
        select,
    )
}

/// A scroll step over a node of a list that does not fit: `vertical` > 0 moves down (the first shown item grows by that many, never past
/// the last page), < 0 moves up (never before the first item).
fn scroll_next(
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
fn press_next(composed: &Composed, node: NodeId, local: &Local<'_>) -> Next {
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

/// A key nobody typed with: a window shortcut when a menu line has it, else Tab and Shift+Tab move the focus.
fn key_next(composed: &Composed, key: &str, local: &Local<'_>) -> Next {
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
fn block_of(scene: &Scene, node: NodeId) -> Option<BlockName> {
    fn find(from: &Node, node: NodeId) -> Option<BlockName> {
        if from.id == node {
            return Some(from.block.clone());
        }
        from.children.iter().find_map(|child| find(child, node))
    }
    find(&scene.root, node)
}
