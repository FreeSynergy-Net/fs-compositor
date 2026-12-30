//! The best fit of a column: a double click on the border of a column head asks the engine how wide the widest text of the column is (only an
//! engine can measure text), and the column becomes that wide (kept between the least and the most a column may be) like a resize that ends.
//!
//! Pattern: Pure decision over the composed window, and one setter that asks the engine outside the lock.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_contract::{EngineRefusal, WindowRef};
use fs_core_engine::{Gesture, NodeId};
use fs_object_grid_layout::GridKey;

use super::actor::Actor;
use super::compositor::{Ports, StampedView};
use super::connection::Drawer;
use super::decide::Next;
use super::head::HeadStep;
use crate::compose::Composed;
use crate::description::ElementId;

/// The column whose border was double clicked: the table, its field, the table node and the place among the column nodes.
pub(super) struct FitAsk {
    place: ElementId,
    field: String,
    table: NodeId,
    index: u32,
}

/// What a double click comes to: asking for the best fit of the column when it is on the border of a head of a table the person can change;
/// nothing else is changed by it. None for any other gesture.
pub(super) fn fit_next(composed: &Composed, gesture: &Gesture) -> Option<Next> {
    let Gesture::DoubleClick(point) = gesture else {
        return None;
    };
    let hit = composed.head_hit(*point)?;
    if !hit.border || !composed.can_change(&hit.place) {
        return Some(Next::Nothing);
    }
    Some(Next::Fit(Box::new(FitAsk {
        place: hit.place,
        field: hit.field,
        table: hit.table,
        index: hit.index,
    })))
}

impl<P: Ports> StampedView<P> {
    /// The column of `ask` becomes as wide as the engine measures its widest text; the host is told the layout like at the end of a resize.
    /// The engine answers none when it cannot measure: nothing changes then.
    pub(super) fn fit_column(
        &self,
        subject: &fs_core_compositor_contract::ActorRef,
        actor: &Actor,
        window: WindowRef,
        ask: &FitAsk,
    ) -> Result<Option<(GridKey, String)>, EngineRefusal> {
        let target = {
            let mut table = self.compositor.lock();
            let owned = table.own(subject, window)?;
            owned.drawn.as_ref().map(|drawn| drawn.target)
        };
        let Some(target) = target else {
            return Ok(None);
        };
        // the engine measures outside the lock
        let Some(pixels) = self
            .compositor
            .shared
            .draw
            .fit_width(target, ask.table, ask.index)
        else {
            return Ok(None);
        };
        let change = {
            let mut table = self.compositor.lock();
            let owned = table.own(subject, window)?;
            owned.drawn.as_ref().and_then(|drawn| {
                drawn
                    .composed
                    .resized_layout(&ask.place, &ask.field, pixels)
            })
        };
        self.set_head(
            subject,
            actor,
            window,
            HeadStep {
                gesture: None,
                change,
                emit: true,
                sort: None,
                abort: false,
            },
        )
    }

    /// Every drawn column of the table `place` becomes as wide as the engine measures its widest text (the columns the engine cannot measure
    /// keep their width); the host is told the layout like at the end of a resize.
    pub(super) fn fit_all_columns(
        &self,
        subject: &fs_core_compositor_contract::ActorRef,
        actor: &Actor,
        window: WindowRef,
        place: &ElementId,
    ) -> Result<Option<(GridKey, String)>, EngineRefusal> {
        let (target, columns) = {
            let mut table = self.compositor.lock();
            let owned = table.own(subject, window)?;
            let Some(drawn) = owned.drawn.as_ref() else {
                return Ok(None);
            };
            (drawn.target, drawn.composed.drawn_columns(place))
        };
        // the engine measures outside the lock
        let measured: Vec<(String, u32)> = columns
            .into_iter()
            .filter_map(|(field, index, node)| {
                let pixels = self.compositor.shared.draw.fit_width(target, node, index)?;
                Some((field, pixels))
            })
            .collect();
        let change = {
            let mut table = self.compositor.lock();
            let owned = table.own(subject, window)?;
            owned
                .drawn
                .as_ref()
                .and_then(|drawn| drawn.composed.best_fit_all_layout(place, &measured))
        };
        self.set_head(
            subject,
            actor,
            window,
            HeadStep {
                gesture: None,
                change,
                emit: true,
                sort: None,
                abort: false,
            },
        )
    }
}
