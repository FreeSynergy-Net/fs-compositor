//! Places to nodes: one block place is one node (with its title and text slots, and one item node per record of its source), a frame
//! place is a container node. Names are checked here: a block with the trusted prefix is refused, a block the engine cannot draw is
//! refused (`block-unsupported`). The routes of presses (an action of the description at the place, or a command binding) are collected
//! per node id, privately.
//!
//! Pattern: Builder (a walk over the description with a counter for opaque node ids).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::{HashMap, HashSet};

use fs_core_engine_contract::{
    BlockName, DisplayText, Node, NodeId, NodeState, SlotName, SlotValue, StateFlag,
    TRUSTED_BLOCK_PREFIX,
};

use super::layout::Rect;
use super::live::LiveTexts;
use super::records::{Field, Record};
use super::refusal::{ComposeCode, ComposeRefusal, refuse};
use super::routes::{Route, Scroll};
use super::run::BlockSupport;
use super::settings::ComposeSettings;
use crate::description::{
    Action, BindFrom, BlockPlace, Description, FramePlace, Name, Place, PlaceContent, PlaceFrame,
    Trigger, Word,
};

pub(crate) struct Build<'a> {
    pub(crate) description: &'a Description,
    pub(crate) supported: &'a BlockSupport,
    pub(crate) settings: &'a ComposeSettings,
    /// The records by source, at index source number - 1.
    pub(crate) records: &'a [Vec<Record>],
    /// What the live views show now.
    pub(crate) views: &'a LiveTexts,
    /// The window-local state of the menu.
    pub(crate) menu: &'a super::menu::MenuState,
    pub(crate) next: u64,
    pub(crate) routes: HashMap<NodeId, Route>,
    /// The menu lines that open below themselves, by node.
    pub(crate) openers: HashMap<NodeId, Vec<crate::description::ElementId>>,
    /// The nodes of the menu (bar and entries).
    pub(crate) menu_nodes: HashSet<NodeId>,
    /// The nodes that take the focus on a press, with their place.
    pub(crate) focusables: HashMap<NodeId, crate::description::ElementId>,
    /// The places that take the focus, in the order of the description (the order of Tab).
    pub(crate) focus_order: Vec<crate::description::ElementId>,
    /// The record each item node shows.
    pub(crate) items: HashMap<NodeId, fs_core_value::Reference>,
    /// The nodes of a list that does not fit, with the place that scrolls.
    pub(crate) scrolls: HashMap<NodeId, Scroll>,
    /// What compose left out, for the result.
    pub(crate) notes: Vec<super::note::ComposeNote>,
}

pub(super) fn text(value: &str, what: &str) -> Result<DisplayText, ComposeRefusal> {
    DisplayText::new(value).map_err(|_| refuse(ComposeCode::TextBad, "what", what))
}

pub(super) fn slot(name: &str) -> Result<SlotName, ComposeRefusal> {
    SlotName::parse(name).map_err(|_| refuse(ComposeCode::TextBad, "what", name))
}

impl Build<'_> {
    pub(super) fn id(&mut self) -> NodeId {
        self.next += 1;
        NodeId::new(self.next)
    }

    /// The displayed text of a text key: the configured language, else the first language that has the key.
    pub(crate) fn message(&self, key: &Name) -> Option<&str> {
        let all = self.description.messages.iter().filter(|m| &m.key == key);
        let mut first = None;
        for message in all {
            if message.lang == self.settings.language {
                return Some(message.text.as_str());
            }
            first.get_or_insert(message.text.as_str());
        }
        first
    }

    /// The block a node is composed with: the block itself when the engine lists it, else the named fallback of the settings when the
    /// engine lists that one; never a block the engine did not list. A block with the trusted prefix is always refused.
    pub(super) fn named(&self, block: &BlockName) -> Result<BlockName, ComposeRefusal> {
        let word = block.as_str();
        if word.starts_with(TRUSTED_BLOCK_PREFIX) {
            return Err(refuse(ComposeCode::TrustedBlockName, "block", word));
        }
        if self.supported.contains(block) {
            return Ok(block.clone());
        }
        self.settings
            .fallbacks
            .iter()
            .find(|(wanted, instead)| wanted == block && self.supported.contains(instead))
            .map(|(_, instead)| instead.clone())
            .ok_or_else(|| refuse(ComposeCode::BlockUnsupported, "block", word))
    }

    pub(super) fn container(&mut self, word: &str, area: Rect) -> Result<Node, ComposeRefusal> {
        let block =
            BlockName::parse(word).map_err(|_| refuse(ComposeCode::TextBad, "what", word))?;
        let block = self.named(&block)?;
        Ok(Node::new(self.id(), block, area.geometry()?))
    }

    /// The page: a container node of the frame word; its places stack top to bottom.
    pub(crate) fn page(
        &mut self,
        frame: &str,
        places: &[Place],
        area: Rect,
    ) -> Result<Node, ComposeRefusal> {
        let mut node = self.container(frame, area)?;
        // The title of the description is the title of the WINDOW (a slot of the client tree); the program identity is the frame's.
        if let Some(shown) = self.message(&self.description.title.clone()) {
            node = node.with_slot(slot("title")?, SlotValue::Text(text(shown, "title")?));
        }
        // The menu bar, when the description has a menu, takes the top strip of the page; the places share the rest. The bar is the LAST
        // child of the page: the lines below a line are drawn over the places and a press there reaches the line, not the place under it.
        let (bar, area) = if super::standard::expanded(&self.description.menu).is_empty() {
            (None, area)
        } else {
            let strip = self.settings.menu_height.min(area.height);
            let bar = self.menu_bar(Rect {
                height: strip,
                ..area
            })?;
            (
                bar,
                Rect {
                    y: area.y + i32::try_from(strip).unwrap_or(i32::MAX),
                    height: area.height - strip,
                    ..area
                },
            )
        };
        let shares = area.share_rows(&self.fixed_heights(places));
        for (place, share) in places.iter().zip(shares) {
            node.children.push(self.place(place, share)?);
        }
        node.children.extend(bar);
        Ok(node)
    }

    /// The fixed height of each place: a place that holds a one-line block without a source has the height of a line.
    fn fixed_heights(&self, places: &[Place]) -> Vec<Option<u32>> {
        places
            .iter()
            .map(|place| match &place.content {
                PlaceContent::Block(block)
                    if block.source.is_none()
                        && self.settings.line_blocks.contains(&block.block) =>
                {
                    Some(self.settings.line_height)
                }
                _ => None,
            })
            .collect()
    }

    fn place(&mut self, place: &Place, area: Rect) -> Result<Node, ComposeRefusal> {
        match &place.content {
            PlaceContent::Block(block) => self.block(place, block, area),
            PlaceContent::Frame(frame) => self.frame(frame, area),
        }
    }

    fn frame(&mut self, frame: &FramePlace, area: Rect) -> Result<Node, ComposeRefusal> {
        let setting = |name: &str| {
            frame
                .set
                .iter()
                .find(|s| s.name.as_str() == name)
                .map(|s| s.value.as_str())
        };
        let mut node = self.container(frame.frame.word(), area)?;
        if frame.frame == PlaceFrame::Tabs {
            {
                let wanted = setting("active");
                let active = frame
                    .children
                    .iter()
                    .find(|child| Some(child.at.as_str()) == wanted)
                    .or_else(|| frame.children.first());
                node = node.with_slot(
                    slot("count")?,
                    SlotValue::Number(i64::try_from(frame.children.len()).unwrap_or(i64::MAX)),
                );
                if let Some(child) = active {
                    node.children.push(self.place(child, area)?);
                }
            }
        } else {
            {
                let along_x = setting("direction") != Some("rows");
                let shares = if along_x {
                    area.share(frame.children.len(), true)
                } else {
                    area.share_rows(&self.fixed_heights(&frame.children))
                };
                for (child, share) in frame.children.iter().zip(shares) {
                    node.children.push(self.place(child, share)?);
                }
            }
        }
        Ok(node)
    }

    fn action_for(&self, place: &Place) -> Option<&Action> {
        self.description.actions.iter().find(|a| {
            a.at.as_ref() == Some(&place.element)
                && matches!(a.trigger, Trigger::Activate | Trigger::Button)
        })
    }

    fn block(
        &mut self,
        place: &Place,
        block: &BlockPlace,
        area: Rect,
    ) -> Result<Node, ComposeRefusal> {
        let used = self.named(&block.block)?;
        let mut node = Node::new(self.id(), used, area.geometry()?);
        if self.settings.typing_blocks.contains(&block.block) {
            self.focusables.insert(node.id, place.element.clone());
            self.focus_order.push(place.element.clone());
            if self.menu.focus.as_ref() == Some(&place.element) {
                node = node.with_state(NodeState::default().with(StateFlag::Focused));
            }
        }
        for (key, name) in [(&block.title, "title"), (&block.text, "text")] {
            if let Some(shown) = key.as_ref().and_then(|key| self.message(key)) {
                node = node.with_slot(slot(name)?, SlotValue::Text(text(shown, name)?));
            }
        }
        // A slot bound to a live view shows the text the view shows now; a view that shows nothing leaves the slot empty. A slot that holds a
        // flag (a setting of compose) is `true` while the view shows a text and `false` otherwise.
        for bind in &block.binds {
            let BindFrom::View(view) = &bind.from else {
                continue;
            };
            let shown = self.views.get(view).filter(|shown| !shown.is_empty());
            if self.settings.flag_slots.contains(&bind.slot) {
                node = node.with_slot(bind.slot.clone(), SlotValue::Flag(shown.is_some()));
            } else if let Some(shown) = shown
                && let Ok(shown) = DisplayText::new(shown)
            {
                // A text the display refuses (too long) leaves the slot empty; it never fails the window.
                node = node.with_slot(bind.slot.clone(), SlotValue::Text(shown));
            }
        }
        let command = self
            .action_for(place)
            .map(|a| (a.source, a.command.clone(), a.confirm))
            .or_else(|| {
                block
                    .binds
                    .iter()
                    .find_map(|bind| match (&bind.from, block.source) {
                        (BindFrom::Command(command), Some(source)) => {
                            Some((source, command.clone(), false))
                        }
                        _ => None,
                    })
            });
        let Some(source) = block.source else {
            return Ok(self.route_of(node, None, command));
        };
        let items = self
            .records
            .get(usize::try_from(source).unwrap_or(0).wrapping_sub(1));
        let Some(records) = items else {
            return Ok(self.route_of(node, None, command));
        };
        let fit = (area.height / self.settings.item_height) as usize;
        // The items that do not fit are scrolled: the window keeps the first shown item of this place (never past the last page).
        let last_first = records.len().saturating_sub(fit);
        let first = self
            .menu
            .scroll
            .get(&place.element)
            .copied()
            .unwrap_or(0)
            .min(last_first);
        if records.len() > fit {
            let count = i64::try_from(records.len()).unwrap_or(i64::MAX);
            let offset = i64::try_from(first).unwrap_or(i64::MAX);
            node = node
                .with_slot(slot("count")?, SlotValue::Number(count))
                .with_slot(slot("offset")?, SlotValue::Number(offset));
            self.scrolls.insert(
                node.id,
                Scroll {
                    place: place.element.clone(),
                    last_first,
                },
            );
        }
        for (index, record) in records.iter().skip(first).take(fit).enumerate() {
            let at = Rect {
                y: area.y
                    + i32::try_from(
                        u32::try_from(index)
                            .unwrap_or(u32::MAX)
                            .saturating_mul(self.settings.item_height),
                    )
                    .unwrap_or(i32::MAX),
                height: self.settings.item_height,
                ..area
            };
            let item = self.item(block, record, at, command.as_ref())?;
            if records.len() > fit {
                self.scrolls.insert(
                    item.id,
                    Scroll {
                        place: place.element.clone(),
                        last_first,
                    },
                );
            }
            node.children.push(item);
        }
        Ok(self.route_of(node, None, command))
    }

    fn item(
        &mut self,
        block: &BlockPlace,
        record: &Record,
        at: Rect,
        command: Option<&(u32, crate::description::CommandName, bool)>,
    ) -> Result<Node, ComposeRefusal> {
        let block_name = self.settings.item_block.clone();
        let block_name = self.named(&block_name)?;
        let mut node = Node::new(self.id(), block_name, at.geometry()?);
        for bind in &block.binds {
            let BindFrom::Field { path, .. } = &bind.from else {
                continue;
            };
            let value = match record.fields.get(path.as_str()) {
                Some(Field::Text(shown)) => SlotValue::Text(text(shown, path.as_str())?),
                Some(Field::Number(number)) => SlotValue::Number(*number),
                Some(Field::Flag(flag)) => SlotValue::Flag(*flag),
                Some(Field::Secret) => SlotValue::Masked,
                None => continue,
            };
            node = node.with_slot(bind.slot.clone(), value);
        }
        if let Some(id) = &record.id {
            self.items.insert(node.id, id.clone());
            if self.menu.selection.as_ref() == Some(id) {
                node = node.with_state(NodeState::default().with(StateFlag::Selected));
            }
        }
        // A record without an id has no route: a press on its item hands nothing.
        let command = command.filter(|_| record.id.is_some());
        Ok(self.route_of(node, record.id.clone(), command.cloned()))
    }

    fn route_of(
        &mut self,
        node: Node,
        record: Option<fs_core_value::Reference>,
        command: Option<(u32, crate::description::CommandName, bool)>,
    ) -> Node {
        if let Some((source, command, confirm)) = command {
            // An item with a record carries the record; the block itself (no record) is a route only when it has no items.
            if record.is_some() || node.children.is_empty() {
                self.routes.insert(
                    node.id,
                    Route {
                        source,
                        record,
                        command,
                        confirm,
                        needs_selection: false,
                        shell: None,
                    },
                );
            }
        }
        node
    }
}
