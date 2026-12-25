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

    /// One raw input into `window`.
    ///
    /// # Errors
    /// `delegation-required` for the plain stamp, `window-unknown` for a window that is not this subject's, and what the sink refuses.
    pub fn input(&self, window: WindowRef, raw: RawInput) -> Result<InputOutcome, EngineRefusal> {
        let (subject, actor) = self.parts()?;
        let shared = &self.compositor.shared;
        self.mark_for_ai(&subject, &actor, window)?;
        let request = {
            let mut table = self.compositor.lock();
            table.touch(&subject, shared.clock.now(), &shared.limits);
            let owned = table.own(&subject, window)?;
            let drawn = owned
                .drawn
                .as_ref()
                .ok_or_else(|| refuse(EngineCode::WindowUnknown))?;
            let press = matches!(raw.gesture, Gesture::Press(_));
            match route_input(drawn.composed.scene(), raw) {
                Routed::Trusted(event) => {
                    return Ok(InputOutcome::Trusted(CompositorEvent::Trusted {
                        window,
                        event,
                    }));
                }
                Routed::Client(event) if press => {
                    drawn.composed.route(event.node).map(|route| ActionRequest {
                        window,
                        source: route.source,
                        command: route.command.clone(),
                        record: route.record.clone(),
                        params: Vec::new(),
                        confirm: route.confirm,
                    })
                }
                _ => None,
            }
        };
        let Some(request) = request else {
            return Ok(InputOutcome::Ignored);
        };
        shared.sink.hand_off(&subject.0, &actor, request.clone())?;
        Ok(InputOutcome::HandedOff(request))
    }
}
