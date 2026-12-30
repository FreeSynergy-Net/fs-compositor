//! The menu of a column head (a right click on it): the lines "hide this column", "sort ascending", "sort descending" and one line "add
//! column <field>" for every field of the table that is not drawn. The window keeps which head the menu stands at ([`HeadMenu`]); compose
//! draws its lines as menu entries at the pointer and notes, privately, what a press on each line does ([`HeadAction`]) and where it is.
//!
//! Pattern: Command (a line is one action over a column) built by a Builder walk over the table facts.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_component::grid::{Grid, SortOrder};
use fs_core_compositor_component::grid_field::GridField;
use fs_core_compositor_component::grid_head_menu::{HeadMenuEntry, HeadMenuWords, head_menu};
use fs_core_engine::{MENU_ENTRY, Node, NodeState, Point, SlotValue, StateFlag};

use super::build::{Build, slot, text};
use super::layout::Rect;
use super::menu::SortChoice;
use super::refusal::ComposeRefusal;
use crate::description::ElementId;

/// The head a menu stands at: the table, the field of the column and where the pointer was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeadMenu {
    /// The table.
    pub place: ElementId,
    /// The field of the column.
    pub field: String,
    /// Where the menu opens (the pointer).
    pub at: Point,
}

/// What a press on a line of the head menu does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HeadAction {
    /// The column is hidden.
    Hide(ElementId, String),
    /// The column of a field that was not drawn is added.
    Show(ElementId, String),
    /// The table is sorted by the column.
    Sort(ElementId, SortChoice),
    /// Every drawn column of the table becomes as wide as its widest text.
    BestFit(ElementId),
    /// The check of the last drawn column: pressing it changes nothing and the menu stays as it is.
    Locked,
    /// The layout of the person for the table is given up: every column stands as the description gives it.
    Reset(ElementId),
}

/// One line of the head menu before it is a node: its words, what a press does (none: nothing), whether it is checked or selected, and whether it is a divider.
struct MenuLine {
    label: String,
    action: Option<HeadAction>,
    on: bool,
    divider: bool,
    /// A press leaves the menu open: what the entry of the component says (`HeadMenuEntry::stays_open`), the one rule.
    stays_open: bool,
    /// The last drawn column: its check cannot be taken away.
    locked: bool,
}

/// One line of the head menu as the window drew it: what a press does, whether the menu stays open after it, and where the line is (left, top, width, height).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HeadLine {
    pub(crate) action: HeadAction,
    pub(crate) stays_open: bool,
    pub(crate) rect: (i32, i32, u32, u32),
}

impl Build<'_> {
    /// The page, and the lines of the open head menu as the last children of its root.
    pub(crate) fn page_with_head_menu(
        &mut self,
        frame: &str,
        navigation: crate::description::Navigation,
        places: &[crate::description::Place],
        area: Rect,
    ) -> Result<Node, ComposeRefusal> {
        let mut root = self.page(frame, navigation, places, area)?;
        root.children.extend(self.head_menu_nodes(area)?);
        Ok(root)
    }

    /// The lines of the head menu, from the ONE builder of the component (`grid_head_menu::head_menu`): a check per field of the table (drawn or
    /// not; pressing it shows or hides the column, except the last one that is drawn, which stays), a divider, and the two sorts of the dragged
    /// column. A line that does nothing carries no action.
    fn head_menu_lines(&self, menu: &HeadMenu) -> Vec<MenuLine> {
        let Some(facts) = self.tables.get(&menu.place) else {
            return Vec::new();
        };
        let shown: Vec<&str> = self
            .heads
            .values()
            .filter(|head| head.place == menu.place)
            .map(|head| head.field.as_str())
            .collect();
        let fields: Vec<GridField> = facts
            .grid
            .columns
            .iter()
            .filter_map(|column| {
                column.layout_id().map(|id| GridField {
                    id: id.to_owned(),
                    label: column.label.clone(),
                    sortable: column.sortable,
                })
            })
            .take(self.settings.max_fields)
            .collect();
        let drawn = Grid {
            columns: facts
                .grid
                .columns
                .iter()
                .filter(|column| column.layout_id().is_some_and(|id| shown.contains(&id)))
                .cloned()
                .collect(),
            ..Grid::default()
        };
        let current = self
            .menu
            .sort
            .get(&menu.place)
            .filter(|choice| choice.field == menu.field)
            .map(|choice| {
                if choice.descending {
                    SortOrder::Descending
                } else {
                    SortOrder::Ascending
                }
            });
        let words = HeadMenuWords {
            ascending: self.head_word("head-menu-sort-ascending"),
            descending: self.head_word("head-menu-sort-descending"),
            best_fit: self.head_word("head-menu-best-fit"),
            reset: self.head_word("head-menu-reset"),
        };
        let sortable = fields.iter().any(|f| f.id == menu.field && f.sortable);
        head_menu(&fields, &drawn, sortable, current, &words)
            .into_iter()
            .map(|entry| self.head_menu_line(menu, entry))
            .collect()
    }

    /// One line of the head menu for one entry of the component's builder.
    fn head_menu_line(&self, menu: &HeadMenu, entry: HeadMenuEntry) -> MenuLine {
        let stays_open = entry.stays_open();
        match entry {
            HeadMenuEntry::Check {
                id,
                label,
                checked,
                locked,
            } => MenuLine {
                action: if !checked {
                    Some(HeadAction::Show(menu.place.clone(), id))
                } else if !locked {
                    Some(HeadAction::Hide(menu.place.clone(), id))
                } else {
                    Some(HeadAction::Locked)
                },
                label,
                on: checked,
                divider: false,
                stays_open,
                locked,
            },
            HeadMenuEntry::More { count } => MenuLine {
                label: format!("{} {count}", self.head_word("head-menu-more")),
                action: None,
                on: false,
                divider: false,
                stays_open,
                locked: false,
            },
            HeadMenuEntry::BestFit { label } => MenuLine {
                label,
                action: Some(HeadAction::BestFit(menu.place.clone())),
                on: false,
                divider: false,
                stays_open,
                locked: false,
            },
            HeadMenuEntry::ResetLayout { label } => MenuLine {
                label,
                action: Some(HeadAction::Reset(menu.place.clone())),
                on: false,
                divider: false,
                stays_open,
                locked: false,
            },
            HeadMenuEntry::Divider => MenuLine {
                label: String::new(),
                action: None,
                on: false,
                divider: true,
                stays_open,
                locked: false,
            },
            HeadMenuEntry::Sort {
                order,
                label,
                selected,
            } => MenuLine {
                label,
                action: Some(HeadAction::Sort(
                    menu.place.clone(),
                    SortChoice {
                        field: menu.field.clone(),
                        descending: order == SortOrder::Descending,
                    },
                )),
                on: selected,
                divider: false,
                stays_open,
                locked: false,
            },
        }
    }

    /// The lines of the head menu as menu entry nodes, one row each below the pointer (moved up and left so that the menu stays inside `area`);
    /// none when no menu is open or its table is gone (a layout changed under it). A checked or selected line carries the state `Selected`, a
    /// divider the flag `separator`, a line that does nothing the state `Disabled`.
    pub(crate) fn head_menu_nodes(&mut self, area: Rect) -> Result<Vec<Node>, ComposeRefusal> {
        let Some(menu) = self.menu.head_menu.clone() else {
            return Ok(Vec::new());
        };
        let lines = self.head_menu_lines(&menu);
        let height = self.settings.menu_height;
        let (width, rows) = (
            self.settings.menu_panel_width,
            u32::try_from(lines.len()).unwrap_or(u32::MAX),
        );
        let clamp = |at: i32, start: i32, room: u32, need: u32| {
            let last = i64::from(start) + i64::from(room) - i64::from(need);
            i32::try_from(i64::from(at).min(last).max(i64::from(start))).unwrap_or(start)
        };
        let origin = Point {
            x: clamp(menu.at.x, area.x, area.width, width),
            y: clamp(menu.at.y, area.y, area.height, height.saturating_mul(rows)),
        };
        let block = fs_core_engine::BlockName::parse(MENU_ENTRY).expect("a valid block name");
        let block = self.named(&block)?;
        let mut nodes = Vec::new();
        for (index, line) in lines.into_iter().enumerate() {
            let at = Rect {
                x: origin.x,
                y: origin.y.saturating_add(
                    i32::try_from(height.saturating_mul(u32::try_from(index).unwrap_or(u32::MAX)))
                        .unwrap_or(i32::MAX),
                ),
                width,
                height,
            };
            let mut node = Node::new(self.id(), block.clone(), at.geometry()?);
            if line.divider {
                node = node.with_slot(slot("separator")?, SlotValue::Flag(true));
            } else {
                node = node.with_slot(slot("label")?, SlotValue::Text(text(&line.label, "label")?));
                let mut state = NodeState::default();
                if line.on {
                    state = state.with(StateFlag::Selected);
                }
                if line.action.is_none() || line.locked {
                    state = state.with(StateFlag::Disabled);
                }
                node = node.with_state(state);
                if line.stays_open {
                    node = node.with_slot(slot("stays-open")?, SlotValue::Flag(true));
                }
                if line.locked {
                    node = node.with_slot(slot("locked")?, SlotValue::Flag(true));
                }
            }
            self.menu_nodes.insert(node.id);
            if let Some(action) = line.action {
                self.head_lines.push(HeadLine {
                    action,
                    stays_open: line.stays_open,
                    rect: (at.x, at.y, at.width, at.height),
                });
            }
            nodes.push(node);
        }
        Ok(nodes)
    }

    /// The text of a line word: the shared text, else the key itself (never blank).
    fn head_word(&self, key: &str) -> String {
        crate::description::Name::parse(key)
            .and_then(|name| {
                self.settings
                    .shared_texts
                    .lookup(&name, &self.settings.language)
                    .map(str::to_owned)
            })
            .unwrap_or_else(|| super::head_words::default_word(key).to_owned())
    }
}
