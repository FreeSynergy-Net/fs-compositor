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

use fs_core_engine_contract::DrawTarget;
use fs_engine_compositor_contract::{ActorRef, EngineCode, EngineRefusal, WindowRef, WindowState};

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
    /// Composes every window of the subject and draws again ONLY those whose scene is not the one last drawn (a clock that ticked, a
    /// language that changed, new records): for a host that asks on a timer. A window whose scene is the same is not drawn on the engine
    /// again (its private routes are kept current). Same rules as [`StampedView::redraw_all`]: stacking order, one refusal does not stop
    /// the others, the place, menu state, focus and AI mark stay. The answer lists the windows drawn in `done` and the windows that could
    /// not be composed or drawn in `failed`; a window that did not change is in neither.
    ///
    /// # Errors
    /// `delegation-required` for the plain stamp.
    pub fn redraw_changed(&self) -> Result<Redrawn, EngineRefusal> {
        let (subject, actor) = self.parts()?;
        let windows = self.windows_of_subject(&subject);
        let mut out = Redrawn::default();
        for (window, _, state, surface, marked) in windows {
            let one = (|| -> Result<bool, EngineRefusal> {
                let (composed, marked) = self.compose_for(window, &state, &actor, marked)?;
                let same = {
                    let table = self.compositor.lock();
                    table
                        .windows
                        .get(&window)
                        .and_then(|owned| owned.drawn.as_ref())
                        .is_some_and(|drawn| drawn.composed.scene() == composed.scene())
                };
                if same {
                    // nothing to draw: the routes of this compose are the current ones
                    if let Some(drawn) = self
                        .compositor
                        .lock()
                        .windows
                        .get_mut(&window)
                        .and_then(|owned| owned.drawn.as_mut())
                    {
                        drawn.composed = composed;
                    }
                    return Ok(false);
                }
                let (drawn, _) = self.draw_composed(Some(surface), composed, marked)?;
                self.store_drawn(&subject, &actor, window, &state, drawn, Commit::Keep)?;
                Ok(true)
            })();
            match one {
                Ok(true) => out.done.push(window),
                Ok(false) => {}
                Err(refusal) => out.failed.push((window, refusal.code())),
            }
        }
        Ok(out)
    }

    /// Draws every window of the subject again (see the module). Windows without a scene yet are left alone.
    ///
    /// # Errors
    /// `delegation-required` for the plain stamp; a refusal of one window is reported in [`Redrawn::failed`], never as an error.
    pub fn redraw_all(&self) -> Result<Redrawn, EngineRefusal> {
        let (subject, actor) = self.parts()?;
        let windows = self.windows_of_subject(&subject);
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

    /// The windows of the subject that have a scene, backmost first.
    fn windows_of_subject(&self, subject: &ActorRef) -> Vec<Open> {
        let table = self.compositor.lock();
        let mut found: Vec<Open> = table
            .windows
            .iter()
            .filter(|(_, owned)| &owned.subject == subject)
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
            .collect();
        found.sort_by_key(|entry| entry.1);
        found
    }
}

/// One open window with a scene: the window, its place in the stack, its state, its surface and its AI mark.
type Open = (WindowRef, u64, WindowState, DrawTarget, bool);
