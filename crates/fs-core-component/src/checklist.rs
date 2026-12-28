//! The values of the block `checklist`: items to tick off, as displayed values only.
//!
//! Pattern: Value Object – plain displayed values (no handler, no record). An item has a label, a tick (done or not) and, when ticking is not
//! allowed now, the reason why (a tick that cannot be set is shown DISABLED with its reason, never hidden).

/// The name of the block.
pub const BLOCK: &str = "checklist";

/// The most items the block draws (data of the block).
pub const MOST_ITEMS: usize = 200;

/// One item of the checklist.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChecklistItem {
    /// The words of the item.
    pub label: String,
    /// The item is done.
    pub done: bool,
    /// The tick cannot be set now.
    pub disabled: bool,
    /// Why the tick cannot be set (shown under the label), when it is disabled and the reason is known.
    pub reason: Option<String>,
}

/// What a checklist shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Checklist {
    /// The items, in order.
    pub items: Vec<ChecklistItem>,
}

impl Checklist {
    /// The items as drawn: at most [`MOST_ITEMS`].
    pub fn shown(&self) -> &[ChecklistItem] {
        &self.items[..self.items.len().min(MOST_ITEMS)]
    }

    /// How many items are done (of all the items).
    pub fn done_count(&self) -> usize {
        self.items.iter().filter(|i| i.done).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_done_count_counts_all_items_and_the_drawn_ones_are_bounded() {
        let list = Checklist {
            items: (0..250)
                .map(|n| ChecklistItem {
                    label: n.to_string(),
                    done: n % 2 == 0,
                    ..ChecklistItem::default()
                })
                .collect(),
        };
        assert_eq!(list.done_count(), 125);
        assert_eq!(list.shown().len(), MOST_ITEMS);
    }
}
