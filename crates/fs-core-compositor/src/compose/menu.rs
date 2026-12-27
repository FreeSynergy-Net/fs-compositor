//! The menu of a description as nodes: a bar node (block `menu-bar`) at the top of the content area whose children are the top-level
//! lines, each a `menu-entry` node; the lines below a line are its child entries, drawn below it. A command line is a press route (the
//! command of its source and nothing else); a line whose condition does not hold is `Disabled` and has NO route (a press on it yields
//! nothing); a line that only opens (a menu, a view, a separator) has no route either. Labels come from the text keys of the description,
//! the shortcut is shown as written.
//!
//! The compositor knows no program or command by name; the block names are a convention with the engine (it lists them in its
//! capabilities), checked at compose like every block.
//!
//! Pattern: Builder (a walk over the menu tree with the node counter of [`Build`]).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine_contract::{BlockName, Node, NodeState, SlotValue, StateFlag};

use super::build::Build;
use super::layout::Rect;
use super::refusal::ComposeRefusal;
use super::routes::Route;
use crate::description::{MenuCondition, MenuKind, MenuLine};

/// The block of the bar.
pub(crate) const MENU_BAR: &str = "menu-bar";
/// The block of one entry.
pub(crate) const MENU_ENTRY: &str = "menu-entry";

/// The window-local state a menu is composed with. It is never stored by the description and never leaves the window.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MenuState {
    /// True while something is selected in the window (the condition `selected` of a line holds then).
    pub selected: bool,
}

impl Build<'_> {
    /// The bar node for the menu of the description, or none when the description has no menu line.
    pub(crate) fn menu_bar(&mut self, area: Rect) -> Result<Option<Node>, ComposeRefusal> {
        let lines = &self.description.menu;
        if lines.is_empty() {
            return Ok(None);
        }
        let mut bar = self.container(MENU_BAR, area)?;
        let shares = area.share(lines.len(), true);
        for (line, share) in lines.iter().zip(shares) {
            bar.children.push(self.entry(line, share)?);
        }
        Ok(Some(bar))
    }

    fn holds(&self, on: Option<&MenuCondition>) -> bool {
        match on {
            None => true,
            Some(MenuCondition::Selected) => self.menu.selected,
        }
    }

    fn entry(&mut self, line: &MenuLine, area: Rect) -> Result<Node, ComposeRefusal> {
        let block = BlockName::parse(MENU_ENTRY).expect("a valid block name");
        self.named(&block)?;
        let mut node = Node::new(self.id(), block, area.geometry()?);
        if let Some(shown) = line.label.as_ref().and_then(|key| self.message(key)) {
            node = node.with_slot(
                super::build::slot("label")?,
                SlotValue::Text(super::build::text(shown, "label")?),
            );
        }
        if let Some(shortcut) = &line.shortcut {
            node = node.with_slot(
                super::build::slot("shortcut")?,
                SlotValue::Text(super::build::text(shortcut.as_str(), "shortcut")?),
            );
        }
        if line.kind == MenuKind::Separator {
            node = node.with_slot(super::build::slot("separator")?, SlotValue::Flag(true));
        }
        let enabled = self.holds(line.on.as_ref());
        if !enabled {
            node = node.with_state(NodeState::default().with(StateFlag::Disabled));
        }
        if enabled
            && line.kind == MenuKind::Command
            && let Some((source, command)) = &line.command
        {
            self.routes.insert(
                node.id,
                Route {
                    source: *source,
                    record: None,
                    command: command.clone(),
                    confirm: false,
                },
            );
        }
        // The lines below a line are drawn below it, one row each, at the width of their parent.
        for (index, child) in line.children.iter().enumerate() {
            let below = Rect {
                y: area.y
                    + i32::try_from(
                        self.settings
                            .menu_height
                            .saturating_mul(u32::try_from(index + 1).unwrap_or(u32::MAX)),
                    )
                    .unwrap_or(i32::MAX),
                height: self.settings.menu_height,
                ..area
            };
            node.children.push(self.entry(child, below)?);
        }
        Ok(node)
    }
}
