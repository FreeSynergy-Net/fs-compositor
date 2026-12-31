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
    /// Returns the reason (the message key of the refusal) when the text rules or the engine refused the copy: the caller tells the person. Nothing
    /// is copied and nothing is told when the text is empty (a secret cell: its line did nothing).
    ///
    /// # Errors
    /// `actor-mismatch` for an actor that is not a person's starter (an AI or machine seat); `window-unknown` for a window that is not this
    /// subject's.
    pub(super) fn copy_cells(
        &self,
        subject: &fs_core_compositor_contract::ActorRef,
        actor: &Actor,
        window: WindowRef,
        (place, row, field, scope): (&ElementId, &str, &str, CopyScope),
    ) -> Result<Option<String>, EngineRefusal> {
        if actor.kind() != ActorKind::Starter {
            return Err(refuse(EngineCode::ActorMismatch));
        }
        let (target, text) = {
            let mut table = self.compositor.lock();
            let owned = table.own(subject, window)?;
            let Some(drawn) = owned.drawn.as_ref() else {
                return Ok(None);
            };
            (
                drawn.target,
                drawn.composed.copy_text(place, row, field, scope),
            )
        };
        let Some(text) = text else {
            return Ok(None);
        };
        let clip = match ClipText::new(&text) {
            Ok(clip) => clip,
            Err(refusal) => return Ok(Some(fs_core_code::message_key(refusal.code()))),
        };
        // a refusal of the engine is shown to the person like the one of the text: the copy never fails silently
        Ok(self
            .compositor
            .shared
            .draw
            .set_clipboard(target, clip)
            .err()
            .map(|refusal| fs_core_code::message_key(refusal.code())))
    }
}
