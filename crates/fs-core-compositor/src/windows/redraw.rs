//! Redraw: one call that draws EVERY window of the subject again, in stacking order (backmost first). The compositor is pull-only (no
//! timer, no push), so after a live value the windows show has changed (the language, a view) the caller makes this ONE call and all
//! windows follow in the same frame step. The place, the stacking order, the menu state, the focus and the AI mark of every window stay
//! as they are; only the scene is drawn again on the window's own surface.
//!
//! One window that cannot be drawn does not stop the others: it is reported, and the window keeps the scene it had.
//!
//! Pattern: Command over the window table (collect under the lock, draw outside it, store each result).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_contract::{EngineCode, EngineRefusal, WindowRef};
use fs_core_engine_contract::DrawTarget;

use super::compositor::{Ports, StampedView};
use super::present::Commit;

/// The windows `redraw_all` drew again and the windows it could not.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Redrawn {
    /// The windows drawn again, backmost first.
    pub done: Vec<WindowRef>,
    /// The windows that could not be drawn again, with the code of the refusal; each keeps the scene it had.
    pub failed: Vec<(WindowRef, EngineCode)>,
}

impl<P: Ports> StampedView<P> {
    /// Draws every window of the subject again (see the module). Windows without a scene yet are left alone.
    ///
    /// # Errors
    /// `delegation-required` for the plain stamp; a refusal of one window is reported in [`Redrawn::failed`], never as an error.
    pub fn redraw_all(&self) -> Result<Redrawn, EngineRefusal> {
        let (subject, actor) = self.parts()?;
        let windows = {
            let table = self.compositor.lock();
            let mut found: Vec<_> = table
                .windows
                .iter()
                .filter(|(_, owned)| owned.subject == subject)
                .filter_map(|(window, owned)| {
                    owned.drawn.as_ref().map(|drawn| {
                        (
                            *window,
                            owned.stacking,
                            owned.state.clone(),
                            drawn.target,
                            owned.marked,
                        )
                    })
                })
                .collect::<Vec<(WindowRef, u64, _, DrawTarget, bool)>>();
            found.sort_by_key(|entry| entry.1);
            found
        };
        let mut out = Redrawn::default();
        for (window, _, state, surface, marked) in windows {
            let drawn = self
                .present(window, &state, &actor, Some(surface), marked)
                .map(|(drawn, _)| drawn)
                .and_then(|drawn| {
                    self.store_drawn(&subject, &actor, window, &state, drawn, Commit::Keep)
                });
            match drawn {
                Ok(()) => out.done.push(window),
                Err(refusal) => out.failed.push((window, refusal.code())),
            }
        }
        Ok(out)
    }
}
