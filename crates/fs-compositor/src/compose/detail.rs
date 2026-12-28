//! The places of a `list-detail` page: the `side` places stand left at the side width, the `main` places take the rest to the right; each
//! group stacks its places top to bottom like any page. Every other place of such a page is not composed and gets a note
//! (`place-not-shown`), because its show condition (an empty list, hidden data) is a later card.
//!
//! Pattern: Builder step (splits the page area left to right, then reuses the stack of `rows`).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine_contract::Node;

use super::build::Build;
use super::layout::Rect;
use super::note::{ComposeNote, NoteCode};
use super::refusal::ComposeRefusal;
use crate::description::Place;

impl Build<'_> {
    /// Composes the places of a `list-detail` page into `node`: `side` left, `main` right, the others noted.
    pub(super) fn list_detail(
        &mut self,
        node: &mut Node,
        places: &[Place],
        area: Rect,
    ) -> Result<(), ComposeRefusal> {
        let side_width = self.settings.side_width.min(area.width / 2);
        let side = Rect {
            width: side_width,
            ..area
        };
        let main = Rect {
            x: area.x + i32::try_from(side_width).unwrap_or(i32::MAX),
            width: area.width - side_width,
            ..area
        };
        for (word, part) in [("side", side), ("main", main)] {
            let group: Vec<&Place> = places
                .iter()
                .filter(|place| place.at.as_str() == word)
                .collect();
            let heights: Vec<Option<u32>> =
                group.iter().map(|place| self.own_height(place)).collect();
            for (place, share) in group.into_iter().zip(super::rows::stack(part, &heights)) {
                node.children.push(self.place(place, share)?);
            }
        }
        for place in places
            .iter()
            .filter(|place| !matches!(place.at.as_str(), "side" | "main"))
        {
            self.notes.push(ComposeNote::new(
                NoteCode::PlaceNotShown,
                place.element.clone(),
            ));
        }
        Ok(())
    }
}
