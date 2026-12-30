//! What the head menu lines "best fit" and "reset layout" ask of the composed window: which columns are drawn (the engine measures each of
//! them), the layout that makes every one as wide as its measure, and the layout that is given up.
//!
//! Pattern: Pure query over the composed window (facts in, a new layout out).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::NodeId;

use super::columns::LayoutChange;
use super::routes::Composed;
use crate::description::ElementId;

impl Composed {
    /// The columns of the table `place` as drawn: the field of each, its place among the column nodes and the table node (what the engine is
    /// asked to measure), in the order they stand. Empty when the table is not a grid the person can change.
    #[must_use]
    pub fn drawn_columns(&self, place: &ElementId) -> Vec<(String, u32, NodeId)> {
        let Some(facts) = self.tables.get(place) else {
            return Vec::new();
        };
        let mut columns: Vec<(String, u32, NodeId)> = self
            .heads
            .values()
            .filter(|head| &head.place == place)
            .map(|head| (head.field.clone(), head.index, facts.node))
            .collect();
        columns.sort_by_key(|(_, index, _)| *index);
        columns
    }

    /// The layout when every drawn column of the table `place` has the room the engine measured for it (`measured`: field and pixels; kept between
    /// the least and the most a column may be). None when the table is not a grid the person can change or nothing was measured.
    #[must_use]
    pub fn best_fit_all_layout(
        &self,
        place: &ElementId,
        measured: &[(String, u32)],
    ) -> Option<LayoutChange> {
        let facts = self.tables.get(place)?;
        if measured.is_empty() {
            return None;
        }
        let pairs: Vec<(&str, u32)> = measured
            .iter()
            .map(|(field, pixels)| (field.as_str(), *pixels))
            .collect();
        Some(LayoutChange {
            place: place.clone(),
            key: facts.key.clone(),
            layout: fs_core_compositor_component::grid_layout::best_fit_all(
                &facts.layout,
                &facts.grid,
                &pairs,
            ),
        })
    }

    /// The layout after "reset layout": the empty one (its text is empty, so the host deletes the stored layout). None when the table is not a
    /// grid the person can change.
    #[must_use]
    pub fn reset_layout(&self, place: &ElementId) -> Option<LayoutChange> {
        let facts = self.tables.get(place)?;
        Some(LayoutChange {
            place: place.clone(),
            key: facts.key.clone(),
            layout: fs_core_compositor_component::grid_layout::reset(),
        })
    }
}
