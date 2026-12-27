//! Input into a window: the compositor routes a raw input against the scene of the window (`route_input`), turns a press on a node with a
//! command into an [`ActionRequest`] (through the private routes) and hands it to the sink; an input of the trusted layer is the
//! compositor's own. Input is per window: a window of another subject is `window-unknown`, so a press can never reach the node of
//! another window.
//!
//! Pattern: Command hand-off (the compositor decides nothing about the action; the workflow host does).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_contract::{EngineCode, EngineRefusal, WindowRef, refuse};
use fs_core_engine_contract::{Gesture, RawInput, Routed, route_input};

use super::action::ActionSink;
use super::action::{ActionRequest, CompositorEvent, InputOutcome};
use super::actor::{Actor, ActorKind};
use super::compositor::{Ports, StampedView};
use super::ports::Clock;
use super::present::Commit;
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
            let drawn = owned
                .drawn
                .as_ref()
                .ok_or_else(|| refuse(EngineCode::WindowUnknown))?;
            let press = matches!(raw.gesture, Gesture::Press(_));
            let closes = matches!(&raw.gesture, Gesture::FocusOut)
                || matches!(&raw.gesture, Gesture::Key(key) if key.as_str() == "escape");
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
                        let node = event.node;
                        if let Some(path) = drawn.composed.opener(node) {
                            // a press on the line that is open closes it (and what is below it); otherwise it opens that path
                            if open_now == path {
                                Next::Open(path[..path.len() - 1].to_vec())
                            } else {
                                Next::Open(path.to_vec())
                            }
                        } else if menu_open && !drawn.composed.is_menu(node) {
                            // a press outside the menu closes it and is consumed: it never reaches the place under the menu
                            Next::Open(Vec::new())
                        } else if let Some(route) = drawn.composed.route(node) {
                            if route.needs_selection && !selected {
                                // the condition is checked again at the press: the selection may have gone since the draw
                                Next::Nothing
                            } else {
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
                        } else {
                            Next::Nothing
                        }
                    }
                    _ => Next::Nothing,
                }
            }
        };
        match next {
            Next::Nothing => Ok(InputOutcome::Ignored),
            Next::Open(open) => {
                self.set_menu(&subject, &actor, window, open)?;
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
    Hand(ActionRequest, bool),
}
