//! The places of a `list-detail` page: the `side` places stand left at the side width, the `main` places take the rest to the right; each
//! group stacks its places top to bottom like any page. The place `empty` shows INSTEAD of the two groups, over the whole area, when every
//! source of the block places of the page has no record; the place `partial` shows as a strip below them when the host marked the data
//! as partial (`partial = true` in a page). Every other place of such a page is not composed and gets a note (`place-not-shown`).
//!
//! Pattern: Builder step (splits the page area left to right, then reuses the stack of `rows`).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::Node;

use super::build::Build;
use super::layout::Rect;
use super::note::{ComposeNote, NoteCode};
use super::refusal::ComposeRefusal;
use crate::description::{Place, PlaceContent};

impl Build<'_> {
    /// Composes the places of a `list-detail` page into `node`: `side` left, `main` right, the others noted.
    pub(super) fn list_detail(
        &mut self,
        node: &mut Node,
        places: &[Place],
        area: Rect,
    ) -> Result<(), ComposeRefusal> {
        if self.page_is_empty(places) {
            let group: Vec<&Place> = places
                .iter()
                .filter(|place| place.at.as_str() == "empty")
                .collect();
            self.stack_places(node, &group, area)?;
            self.note_the_rest(places, &["empty", "side", "main", "partial"]);
            return Ok(());
        }
        let partial: Vec<&Place> = places
            .iter()
            .filter(|place| self.partial && place.at.as_str() == "partial")
            .collect();
        let strip: u32 = partial
            .iter()
            .map(|place| self.own_height(place).unwrap_or(self.settings.frame_height))
            .sum::<u32>()
            .min(area.height / 2);
        let full = area;
        let area = Rect {
            height: area.height - strip,
            ..area
        };
        let side_width = self.side_width(area);
        self.note_side_divider(area, side_width);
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
        if strip > 0 {
            let below = Rect {
                y: full.y + i32::try_from(area.height).unwrap_or(i32::MAX),
                height: strip,
                ..full
            };
            self.stack_places(node, &partial, below)?;
        }
        self.note_the_rest(places, &["side", "main", "partial", "empty"]);
        Ok(())
    }

    /// Whether the page shows no record at all: it has block places with a source, and every such source is empty.
    fn page_is_empty(&self, places: &[Place]) -> bool {
        let sources: Vec<u32> = places
            .iter()
            .filter(|place| matches!(place.at.as_str(), "side" | "main"))
            .filter_map(|place| match &place.content {
                PlaceContent::Block(block) => block.source,
                PlaceContent::Frame(_) => None,
            })
            .collect();
        !sources.is_empty()
            && sources.iter().all(|number| {
                usize::try_from(*number)
                    .ok()
                    .and_then(|n| n.checked_sub(1))
                    .and_then(|index| self.records.get(index))
                    .is_none_or(Vec::is_empty)
            })
    }

    /// Stacks `group` top to bottom in `area` into `node`.
    fn stack_places(
        &mut self,
        node: &mut Node,
        group: &[&Place],
        area: Rect,
    ) -> Result<(), ComposeRefusal> {
        let heights: Vec<Option<u32>> = group.iter().map(|place| self.own_height(place)).collect();
        for (place, share) in group.iter().zip(super::rows::stack(area, &heights)) {
            node.children.push(self.place(place, share)?);
        }
        Ok(())
    }

    /// A note for every place whose name is not one of `shown` (those are composed, or hidden by their condition).
    fn note_the_rest(&mut self, places: &[Place], shown: &[&str]) {
        for place in places
            .iter()
            .filter(|place| !shown.contains(&place.at.as_str()))
        {
            self.notes.push(ComposeNote::new(
                NoteCode::PlaceNotShown,
                place.element.clone(),
            ));
        }
    }
}

impl Build<'_> {
    /// The width of the side of a `list-detail` page: the width the person gave it by moving the divider, else the width of the settings; never
    /// more than half of the page, never less than the least a part may have.
    pub(super) fn side_width(&self, area: Rect) -> u32 {
        let wanted = self.menu.side.unwrap_or(self.settings.side_width);
        wanted.max(self.settings.part_min_width).min(area.width / 2)
    }

    /// Notes the divider at the right edge of the side, for a pointer to hold.
    pub(super) fn note_side_divider(&mut self, area: Rect, side_width: u32) {
        if side_width == 0 {
            return;
        }
        self.dividers.push(super::pointer::Divider {
            kind: super::pointer::DividerKind::Side {
                origin: area.x,
                most: area.width / 2,
            },
            along_x: true,
            line: area.x + i32::try_from(side_width).unwrap_or(i32::MAX),
            cross: (area.y, area.height),
            least: self.settings.part_min_width,
        });
    }
}
