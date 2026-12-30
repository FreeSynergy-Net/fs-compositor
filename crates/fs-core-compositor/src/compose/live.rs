//! The live texts of a window: what each named view shows now, read once per draw and handed to the pure function [`super::compose`].
//! A description binds a slot to a view by name (`view = "<name>"`); the compositor knows no object, program or module behind the name.
//!
//! Pattern: Value object (a closed map from name to shown text) plus a pure walk that lists the names a page asks for.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::BTreeMap;

use crate::description::{BindFrom, Name, Page, Place, PlaceContent};

/// The texts of the live views, by view name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LiveTexts(BTreeMap<Name, String>);

impl LiveTexts {
    /// No view shows anything.
    #[must_use]
    pub fn none() -> Self {
        Self::default()
    }

    /// With the text `shown` for the view `view`.
    #[must_use]
    pub fn with(mut self, view: Name, shown: String) -> Self {
        self.0.insert(view, shown);
        self
    }

    /// The text the view `view` shows, if it was read.
    #[must_use]
    pub fn get(&self, view: &Name) -> Option<&str> {
        self.0.get(view).map(String::as_str)
    }
}

/// The names of the views `page` binds, each once, in byte order.
#[must_use]
pub fn view_names(page: &Page) -> Vec<Name> {
    fn walk(places: &[Place], found: &mut Vec<Name>) {
        for place in places {
            match &place.content {
                PlaceContent::Block(block) => {
                    for bind in &block.binds {
                        if let BindFrom::View(name) = &bind.from {
                            found.push(name.clone());
                        }
                    }
                }
                PlaceContent::Frame(frame) => walk(&frame.children, found),
            }
        }
    }
    let mut found = Vec::new();
    walk(&page.places, &mut found);
    found.sort();
    found.dedup();
    found
}
