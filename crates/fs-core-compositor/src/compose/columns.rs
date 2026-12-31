//! The columns of a table the person can change: what compose noted of the table (its grid key, the grid before the layout and the layout that
//! made it), and the layouts a resize, a move, a hide and an add make of it.
//!
//! Pattern: Value objects and pure queries over a composed window.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::Point;

use super::pointer::DIVIDER_BAND;
use super::routes::Composed;
use crate::description::ElementId;

/// What compose knows of a table the person can change the columns of: the key of its grid, the grid before the layout (every column the person
/// may have, the fields they added included) and the layout that made the table as it is drawn (the hidden fields included).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TableFacts {
    pub(crate) key: fs_object_grid_layout::GridKey,
    pub(crate) grid: fs_core_compositor_component::grid::Grid,
    pub(crate) layout: fs_object_grid_layout::GridLayout,
    /// The node of the table in the scene.
    pub(crate) node: fs_core_engine::NodeId,
    /// The least width of a column in this window (a setting).
    pub(crate) least: u32,
    /// What a copy needs and no more: the fields that hold a secret in some record (never copied) and where the cells of the shown rows stand.
    pub(crate) copy: CopyFacts,
}

/// The facts of a table for a copy of its text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct CopyFacts {
    /// The ids of the fields that hold a secret in at least one record.
    pub(crate) secret: Vec<String>,
    /// The cells of the rows that are drawn, with the row they are in.
    pub(crate) cells: Vec<CellRect>,
    /// The table has more rows than the window composed (the cap): a copy of a column holds the shown lines only, and the line says so.
    pub(crate) cut: bool,
}

/// One drawn cell of a table: the key of its row (the record), the field of its column and where it is (left, top, width, height).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CellRect {
    pub(crate) row: String,
    pub(crate) field: String,
    pub(crate) rect: (i32, i32, u32, u32),
}

/// A column head that a pointer is on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeadHit {
    /// The table.
    pub place: ElementId,
    /// The field of the column.
    pub field: String,
    /// The left edge of the head cell.
    pub left: i32,
    /// The right edge of the head cell.
    pub right: i32,
    /// The place of the head among the column nodes of the table, and the table node (what the engine is asked to measure).
    pub index: u32,
    /// The node of the table in the scene.
    pub table: fs_core_engine::NodeId,
    /// The pointer is on the right border of the head cell (a drag there resizes the column), not on the head itself.
    pub border: bool,
}

/// A new layout of a grid that the person made in this window: the key of the grid, the table and the whole layout. The host writes its text
/// (`GridLayout::to_text`) to the record of the person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayoutChange {
    /// The table.
    pub place: ElementId,
    /// The key of the grid.
    pub key: fs_object_grid_layout::GridKey,
    /// The whole layout now.
    pub layout: fs_object_grid_layout::GridLayout,
}

impl Composed {
    /// The places of the tables whose grid has this key (a grid may stand in more than one place of a page).
    #[must_use]
    pub fn places_of(&self, key: &fs_object_grid_layout::GridKey) -> Vec<ElementId> {
        let mut places: Vec<ElementId> = self
            .tables
            .iter()
            .filter(|(_, facts)| &facts.key == key)
            .map(|(place, _)| place.clone())
            .collect();
        places.sort();
        places
    }

    /// Whether the person can change the columns of the table at `place` (it names a grid): resize, move, hide, add.
    #[must_use]
    pub fn can_change(&self, place: &ElementId) -> bool {
        self.tables.contains_key(place)
    }

    /// The column head under the pointer, with what a drag there would do: the right border of a head resizes the column, the rest of it
    /// can be pressed (sort) or dragged (move the column).
    #[must_use]
    pub fn head_hit(&self, point: Point) -> Option<HeadHit> {
        let node = self.head_at(point)?;
        let head = self.heads.get(&node)?;
        let (left, _, width, _) = head.rect;
        let border =
            i64::from(point.x) >= i64::from(left) + i64::from(width) - i64::from(DIVIDER_BAND);
        Some(HeadHit {
            place: head.place.clone(),
            field: head.field.clone(),
            left,
            right: i32::try_from(i64::from(left) + i64::from(width)).unwrap_or(i32::MAX),
            index: head.index,
            table: self.tables.get(&head.place)?.node,
            border,
        })
    }

    /// The place of the column `field` of the table `place` among the column nodes as drawn; none when it is not drawn.
    #[must_use]
    pub fn column_at(&self, place: &ElementId, field: &str) -> Option<u32> {
        self.heads
            .values()
            .find(|head| &head.place == place && head.field == field)
            .map(|head| head.index)
    }

    /// The layout when the column `field` of the table `place` is `pixels` wide (kept between the least and the most a column may be); none when
    /// the table is not a grid the person can change or has no such column.
    #[must_use]
    pub fn resized_layout(
        &self,
        place: &ElementId,
        field: &str,
        pixels: u32,
    ) -> Option<LayoutChange> {
        let facts = self.tables.get(place)?;
        facts
            .grid
            .columns
            .iter()
            .find(|c| c.layout_id() == Some(field))?;
        // Only the dragged column changes its width: every other column that is drawn keeps the width it is drawn at now (a column that
        // shares what is left would otherwise change with its neighbour), and the columns right of it shift.
        let mut layout = facts.layout.clone();
        for head in self.heads.values().filter(|head| &head.place == place) {
            if head.field != field {
                layout = fs_core_compositor_component::grid_layout::widen(
                    &layout,
                    &facts.grid,
                    &head.field,
                    fs_object_grid_layout::ColumnWidth::fixed_clamped(head.rect.2.max(facts.least)),
                );
            }
        }
        let layout = fs_core_compositor_component::grid_layout::widen(
            &layout,
            &facts.grid,
            field,
            fs_object_grid_layout::ColumnWidth::fixed_clamped(pixels.max(facts.least)),
        );
        Some(LayoutChange {
            place: place.clone(),
            key: facts.key.clone(),
            layout,
        })
    }

    /// The layout when the column `field` of the table `place` is dropped with the pointer at `point`, `grab` pixels right of its left edge: it
    /// stands before the first other column whose middle is right of the MIDDLE OF THE DRAGGED COLUMN (not of the pointer: the column leads the
    /// pointer in the direction it moves), last when none is; none when the table is not a grid the person can change, the column is not drawn, or it
    /// stays where it is.
    #[must_use]
    pub fn reordered_layout(
        &self,
        place: &ElementId,
        field: &str,
        point: Point,
        grab: i32,
    ) -> Option<LayoutChange> {
        let facts = self.tables.get(place)?;
        let own_width = self
            .heads
            .values()
            .find(|head| &head.place == place && head.field == field)
            .map(|head| i64::from(head.rect.2))?;
        let middle_of_dragged = (i64::from(point.x) - i64::from(grab)) * 2 + own_width;
        let mut drawn: Vec<(i64, &str)> = self
            .heads
            .values()
            .filter(|head| &head.place == place)
            .map(|head| {
                let (left, _, width, _) = head.rect;
                (i64::from(left) * 2 + i64::from(width), head.field.as_str())
            })
            .collect();
        drawn.sort_by_key(|(middle, _)| *middle);
        let at = drawn.iter().position(|(_, name)| *name == field)?;
        let others: Vec<&str> = drawn
            .iter()
            .filter(|(_, name)| *name != field)
            .map(|(_, name)| *name)
            .collect();
        let before = drawn
            .iter()
            .filter(|(_, name)| *name != field)
            .take_while(|(middle, _)| *middle < middle_of_dragged)
            .count();
        if before == at {
            return None;
        }
        let mut full = fs_core_compositor_component::grid_layout::full(&facts.layout, &facts.grid);
        full.columns.retain(|entry| entry.id != field);
        let to = match others.get(before) {
            Some(anchor) => full.columns.iter().position(|entry| entry.id == *anchor)?,
            None => others
                .last()
                .and_then(|last| full.columns.iter().position(|entry| entry.id == *last))
                .map_or(0, |p| p + 1),
        };
        let layout = fs_core_compositor_component::grid_layout::move_to(
            &facts.layout,
            &facts.grid,
            field,
            to,
        );
        Some(LayoutChange {
            place: place.clone(),
            key: facts.key.clone(),
            layout,
        })
    }

    /// The layout when the column `field` of the table `place` is hidden (`hidden`) or shown again (not `hidden`): what a menu line "hide" and
    /// "add column" comes to; none when the table is not a grid the person can change or has no such column.
    #[must_use]
    pub fn hidden_layout(
        &self,
        place: &ElementId,
        field: &str,
        hidden: bool,
    ) -> Option<LayoutChange> {
        let facts = self.tables.get(place)?;
        facts
            .grid
            .columns
            .iter()
            .find(|c| c.layout_id() == Some(field))?;
        let act = if hidden {
            fs_core_compositor_component::grid_layout::hide
        } else {
            fs_core_compositor_component::grid_layout::show
        };
        Some(LayoutChange {
            place: place.clone(),
            key: facts.key.clone(),
            layout: act(&facts.layout, &facts.grid, field),
        })
    }

    /// The fields of the table `place` that are not drawn (hidden by the layout, or fields of the object nobody added yet): the lines of the menu
    /// "add column". Empty when the table is not a grid the person can change.
    #[must_use]
    pub fn hidden_fields(&self, place: &ElementId) -> Vec<String> {
        let Some(facts) = self.tables.get(place) else {
            return Vec::new();
        };
        let shown: Vec<&str> = self
            .heads
            .values()
            .filter(|head| &head.place == place)
            .map(|head| head.field.as_str())
            .collect();
        facts
            .grid
            .columns
            .iter()
            .filter_map(fs_core_compositor_component::grid::GridColumn::layout_id)
            .filter(|id| !shown.contains(id))
            .map(str::to_owned)
            .collect()
    }
}
