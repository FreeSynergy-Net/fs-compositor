//! Input into a window: the compositor routes a raw input against the scene of the window (`route_input`), turns a press on a node with a
//! command into an [`ActionRequest`](super::action::ActionRequest) (through the private routes) and hands it to the sink; an input of the trusted layer is the
//! compositor's own. Input is per window: a window of another subject is `window-unknown`, so a press can never reach the node of
//! another window.
//!
//! The decision itself (what a press, a key or a wheel step comes to) is in `decide`.
//!
//! Pattern: Command hand-off (the compositor decides nothing about the action; the workflow host does).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_contract::{EngineCode, EngineRefusal, WindowRef, refuse};
use fs_core_engine::{Gesture, RawInput, Routed, SceneEvent, route_input};

use super::action::ActionSink;
use super::action::{ActionAnswer, CompositorEvent, InputOutcome};
use super::actor::{Actor, ActorKind};
use super::compositor::{Ports, StampedView};
use super::decide::{Local, Next, block_of, key_next, pointer_next, press_next, scroll_next};
use super::ports::Clock;
use super::present::Commit;
use fs_core_value::Reference;

use fs_core_compositor_contract::Engine;

use crate::compose::{Resized, SortChoice, gesture_name, typing_takes};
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

    /// The table at `place` is sorted by `choice`, and the window is drawn again; nothing happens when it is the same.
    fn set_sort(
        &self,
        subject: &fs_core_compositor_contract::ActorRef,
        actor: &Actor,
        window: WindowRef,
        place: ElementId,
        choice: SortChoice,
    ) -> Result<(), EngineRefusal> {
        let (state, surface, marked) = {
            let mut table = self.compositor.lock();
            let owned = table.own(subject, window)?;
            if owned.menu.sort.get(&place) == Some(&choice) {
                return Ok(());
            }
            owned.menu.sort.insert(place, choice);
            (
                owned.state.clone(),
                owned.drawn.as_ref().map(|d| d.target),
                owned.marked,
            )
        };
        let (drawn, _) = self.present(window, &state, actor, surface, marked)?;
        self.store_drawn(subject, actor, window, &state, drawn, Commit::Keep)
    }

    /// A divider was moved: the lengths of the parts of the frame, or the width of the side, become what the pointer made of them, and the
    /// window is drawn again; the divider the pointer holds is kept (or let go) either way.
    fn set_resize(
        &self,
        subject: &fs_core_compositor_contract::ActorRef,
        actor: &Actor,
        window: WindowRef,
        resized: Option<Resized>,
        drag: Option<usize>,
    ) -> Result<(), EngineRefusal> {
        let (state, surface, marked) = {
            let mut table = self.compositor.lock();
            let owned = table.own(subject, window)?;
            let before = (owned.menu.split.clone(), owned.menu.side);
            owned.menu.drag = drag;
            match resized {
                Some(Resized::Split(place, lengths)) => {
                    owned.menu.split.insert(place, lengths);
                }
                Some(Resized::Side(width)) => owned.menu.side = Some(width),
                None => {}
            }
            if before == (owned.menu.split.clone(), owned.menu.side) {
                return Ok(());
            }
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
            let sort_now = owned.menu.sort.clone();
            let drag_now = owned.menu.drag;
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
                sort: &sort_now,
                drag: drag_now,
                window,
            };
            let pointer = pointer_next(&drawn.composed, &raw.gesture, &local);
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
                    Routed::Client(_) | Routed::Dropped if pointer.is_some() => {
                        pointer.unwrap_or(Next::Nothing)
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
                        if (typing && typing_takes(&key, shared.settings.platform)) || repeat {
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
        self.finish(&subject, &actor, window, next)
    }

    /// Does what one input came to, after the lock is released: a menu, focus, scroll or selection change draws the window again; a
    /// hand-off goes to the sink, whose answer alone closes the window.
    fn finish(
        &self,
        subject: &fs_core_compositor_contract::ActorRef,
        actor: &Actor,
        window: WindowRef,
        next: Next,
    ) -> Result<InputOutcome, EngineRefusal> {
        let shared = &self.compositor.shared;
        match next {
            Next::Nothing => Ok(InputOutcome::Ignored),
            Next::Open(open) => {
                self.set_menu(subject, actor, window, open)?;
                Ok(InputOutcome::Ignored)
            }
            Next::Focus(place) => {
                self.set_focus(subject, actor, window, place)?;
                Ok(InputOutcome::Ignored)
            }
            Next::Scroll(place, first) => {
                self.set_scroll(subject, actor, window, place, first)?;
                Ok(InputOutcome::Ignored)
            }
            Next::Resize(resized, drag) => {
                self.set_resize(subject, actor, window, resized, drag)?;
                Ok(InputOutcome::Ignored)
            }
            Next::Sort(place, choice) => {
                self.set_sort(subject, actor, window, place, choice)?;
                Ok(InputOutcome::Ignored)
            }
            Next::Deselect => {
                self.set_selection(subject, actor, window, None)?;
                Ok(InputOutcome::Ignored)
            }
            Next::Select(record) => {
                self.set_selection(subject, actor, window, Some(record))?;
                Ok(InputOutcome::Ignored)
            }
            Next::Hand(request, close_menu, select) => {
                let request = *request;
                // the window closes only when the sink's answer says so
                if shared.sink.hand_off(&subject.0, actor, request.clone())?
                    == ActionAnswer::CloseWindow
                {
                    self.close(window)?;
                    return Ok(InputOutcome::HandedOff(request));
                }
                if close_menu {
                    self.set_menu(subject, actor, window, Vec::new())?;
                }
                if let Some(record) = select {
                    self.set_selection(subject, actor, window, Some(record))?;
                }
                Ok(InputOutcome::HandedOff(request))
            }
        }
    }
}
