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
use super::action::{ActionRequest, CompositorEvent, InputOutcome};
use super::actor::{Actor, ActorKind};
use super::compositor::{Ports, StampedView};
use super::ports::Clock;
use super::present::Commit;
use crate::compose::{Composed, normalize_key, typing_takes};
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
            let selected = owned.menu.selected;
            let open_now = owned.menu.open.clone();
            let focus_now = owned.menu.focus.clone();
            let drawn = owned
                .drawn
                .as_ref()
                .ok_or_else(|| refuse(EngineCode::WindowUnknown))?;
            let press = matches!(raw.gesture, Gesture::Press(_));
            let gesture_key = match &raw.gesture {
                // the automatic repeats of a held key are no shortcut: a destroying shortcut fires on the first press only
                Gesture::Key { key, repeat: false } => normalize_key(key.as_str(), "ctrl"),
                _ => None,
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
                    Routed::Client(event) if press => press_next(
                        &drawn.composed,
                        event.node,
                        &Local {
                            open: &open_now,
                            focus: focus_now.as_ref(),
                            selected,
                            window,
                        },
                    ),
                    // A key goes to the focused node first; a focused typing node takes the keys it types with, every other key (and a
                    // key with no focused node at all) is a window shortcut when a menu line has it.
                    Routed::Client(SceneEvent {
                        node,
                        gesture: Gesture::Key { key, repeat },
                    }) => {
                        let key = normalize_key(key.as_str(), "ctrl").unwrap_or_default();
                        let typing = block_of(drawn.composed.scene(), node)
                            .is_some_and(|block| shared.settings.typing_blocks.contains(&block));
                        if (typing && typing_takes(&key)) || repeat {
                            Next::Nothing
                        } else {
                            key_next(
                                &drawn.composed,
                                &key,
                                focus_now.as_ref(),
                                window,
                                selected,
                                menu_open,
                            )
                        }
                    }
                    Routed::Dropped => gesture_key.map_or(Next::Nothing, |key| {
                        key_next(
                            &drawn.composed,
                            &key,
                            focus_now.as_ref(),
                            window,
                            selected,
                            menu_open,
                        )
                    }),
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
            Next::Hand(request, close_menu) => {
                shared.sink.hand_off(&subject.0, &actor, request.clone())?;
                if close_menu {
                    self.set_menu(&subject, &actor, window, Vec::new())?;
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
    Hand(ActionRequest, bool),
}

/// The hand-off of a route: its condition is checked again against the selection of the window (it may have gone since the draw).
fn hand(route: &crate::compose::Route, window: WindowRef, selected: bool, menu_open: bool) -> Next {
    if route.needs_selection && !selected {
        return Next::Nothing;
    }
    Next::Hand(
        ActionRequest {
            window,
            source: route.source,
            command: route.command.clone(),
            record: route.record.clone(),
            params: Vec::new(),
            confirm: route.confirm,
        },
        menu_open,
    )
}

/// The window-local facts a press is decided with.
struct Local<'a> {
    open: &'a [ElementId],
    focus: Option<&'a ElementId>,
    selected: bool,
    window: WindowRef,
}

/// What a press on `node` comes to: it opens or closes a line, closes an open menu (a press outside is consumed), gives or takes the
/// focus, or hands off the route of the node.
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
        hand(route, local.window, local.selected, menu_open)
    } else if local.focus.is_some() && !composed.is_menu(node) {
        // a press on something that cannot take the focus takes it away
        Next::Focus(None)
    } else {
        Next::Nothing
    }
}

/// A key nobody typed with: a window shortcut when a menu line has it, else Tab and Shift+Tab move the focus.
fn key_next(
    composed: &Composed,
    key: &str,
    focus: Option<&ElementId>,
    window: WindowRef,
    selected: bool,
    menu_open: bool,
) -> Next {
    if composed.shortcut(key).is_none() && (key == "tab" || key == "shift-tab") {
        return tab(composed, focus, key == "shift-tab");
    }
    shortcut(composed, key, window, selected, menu_open)
}

/// Tab (or Shift+Tab) moves the focus to the next place that takes it.
fn tab(composed: &Composed, current: Option<&ElementId>, backwards: bool) -> Next {
    composed
        .next_focus(current, backwards)
        .map_or(Next::Nothing, |place| Next::Focus(Some(place.clone())))
}

/// The window shortcut for a normalized key, if a menu line has it.
fn shortcut(
    composed: &Composed,
    key: &str,
    window: WindowRef,
    selected: bool,
    menu_open: bool,
) -> Next {
    composed.shortcut(key).map_or(Next::Nothing, |route| {
        hand(route, window, selected, menu_open)
    })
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
