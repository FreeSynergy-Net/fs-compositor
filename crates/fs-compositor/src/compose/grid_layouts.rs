//! The layouts of the grids that a person set: the text of each, found by the key `program/frontend/grid` (the key of the record of the
//! settings module). The host hands the texts in; a text that cannot be read is not used and the grid keeps the layout of its program.
//!
//! Pattern: Value object (texts by key) with a lookup that reads the text only when it is asked for.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::BTreeMap;

use fs_compositor_component::grid_layout::{GridLayout, LayoutProblem};

use super::settings::ComposeSettings;
use crate::description::Description;

/// The most layouts a host may hand in.
const MOST_LAYOUTS: usize = 64;
/// The longest key of a layout.
const KEY_MOST: usize = 128;

/// The layout texts by key.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct GridLayouts {
    texts: BTreeMap<String, String>,
}

impl GridLayouts {
    /// The layout of the grid `key`: none when the person set none, the problem when the text cannot be read.
    pub(crate) fn find(&self, key: &str) -> Option<Result<GridLayout, LayoutProblem>> {
        self.texts.get(key).map(|text| GridLayout::parse(text))
    }
}

/// The key of the grid `grid` of `description`: the program (the last word of the kind it extends, in lower case), the frontend and the grid.
pub(crate) fn grid_key(description: &Description, grid: &str) -> String {
    let extends = description.extends.as_str();
    let program = extends.rsplit('.').next().unwrap_or(extends).to_lowercase();
    format!("{program}/{}/{grid}", description.id.as_str())
}

impl ComposeSettings {
    /// With the layout text a person set for the grid `key` (`program/frontend/grid`). A key that is empty or longer than 128 bytes, and a
    /// layout past the 64th, are left out; the text itself is read when the grid is composed.
    #[must_use]
    pub fn with_grid_layout(mut self, key: &str, text: &str) -> Self {
        let known = self.grid_layouts.texts.contains_key(key);
        if !key.is_empty()
            && key.len() <= KEY_MOST
            && (known || self.grid_layouts.texts.len() < MOST_LAYOUTS)
        {
            self.grid_layouts
                .texts
                .insert(key.to_owned(), text.to_owned());
        }
        self
    }
}
