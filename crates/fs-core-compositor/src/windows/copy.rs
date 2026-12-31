//! The copy of a cell, a row or a column of a grid: on a person's press of a line of the cell menu the compositor builds the text from what was
//! composed for the window and hands it to the clipboard of the window's target. Nothing else calls the clipboard: no slot, no program word,
//! no workflow, and never an AI or machine seat (its press is refused, and its right click had no entry). There is no read and no paste.
//!
//! Pattern: One setter that builds outside the engine and calls the engine port once.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_contract::{EngineCode, EngineRefusal, WindowRef, refuse};
use fs_core_engine::ClipText;

use super::actor::{Actor, ActorKind};
use super::compositor::{Ports, StampedView};
use super::connection::Drawer;
use crate::compose::CopyScope;
use crate::description::ElementId;

impl<P: Ports> StampedView<P> {
    /// Copies the cell (row `row`, field `field`), its row or its column of the table `place` to the clipboard of the window.
    ///
    /// Nothing is copied when the text is empty (a secret cell) or the engine's text rules refuse it (too long).
    ///
    /// # Errors
    /// `actor-mismatch` for an actor that is not a person's starter (an AI or machine seat); `window-unknown` for a window that is not this
    /// subject's; `compose-failed` (with the reason) when the engine refuses the clipboard.
    pub(super) fn copy_cells(
        &self,
        subject: &fs_core_compositor_contract::ActorRef,
        actor: &Actor,
        window: WindowRef,
        (place, row, field, scope): (&ElementId, &str, &str, CopyScope),
    ) -> Result<(), EngineRefusal> {
        if actor.kind() != ActorKind::Starter {
            return Err(refuse(EngineCode::ActorMismatch));
        }
        let (target, text) = {
            let mut table = self.compositor.lock();
            let owned = table.own(subject, window)?;
            let Some(drawn) = owned.drawn.as_ref() else {
                return Ok(());
            };
            (
                drawn.target,
                drawn.composed.copy_text(place, row, field, scope),
            )
        };
        let Some(text) = text else {
            return Ok(());
        };
        let Ok(clip) = ClipText::new(&text) else {
            return Ok(());
        };
        self.compositor
            .shared
            .draw
            .set_clipboard(target, clip)
            .map_err(|refusal| {
                refuse(EngineCode::ComposeFailed)
                    .with_text("reason", &fs_core_code::message_key(refusal.code()))
            })
    }
}
