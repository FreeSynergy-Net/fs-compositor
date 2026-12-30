//! The layouts of the grids that a person set: the text of each, found by the `GridKey` (the one key of the component crate, the key of the
//! record of the settings module). The host hands the texts in; a text that cannot be read is not used and the grid keeps the layout of its program.
//!
//! Pattern: Value object (texts by key) with a lookup that reads the text only when it is asked for.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::BTreeMap;

use fs_core_compositor_component::grid_layout::{
    GridKey, GridLayout, LayoutProblem, TEXT_MOST, program_word,
};

use super::settings::ComposeSettings;
use crate::description::Description;

/// The most layouts a host may hand in.
const MOST_LAYOUTS: usize = 64;

/// The layout texts by key.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct GridLayouts {
    texts: BTreeMap<GridKey, String>,
}

impl GridLayouts {
    /// The layout of the grid `key`: none when the person set none, the problem when the text cannot be read.
    pub(crate) fn find(&self, key: &GridKey) -> Option<Result<GridLayout, LayoutProblem>> {
        self.texts.get(key).map(|text| GridLayout::parse(text))
    }
}

/// The key of the grid `grid` of `description`: the ONE key of the component crate, from the program word of the kind the description extends,
/// the id of the frontend and the grid; none when a part is no kebab word.
pub(crate) fn grid_key(description: &Description, grid: &str) -> Option<GridKey> {
    let program = program_word(description.extends.as_str())?;
    GridKey::new(&program, description.id.as_str(), grid).ok()
}

impl ComposeSettings {
    /// With the layout text a person set for the grid `key`. A layout past the 64th key and a text over the bound a layout text can have
    /// (`TEXT_MOST`, 8 KiB) are left out; the text itself is read when the grid is
    /// composed.
    #[must_use]
    pub fn with_grid_layout(mut self, key: &GridKey, text: &str) -> Self {
        let known = self.grid_layouts.texts.contains_key(key);
        let room = known || self.grid_layouts.texts.len() < MOST_LAYOUTS;
        if room && text.len() <= TEXT_MOST {
            self.grid_layouts.texts.insert(key.clone(), text.to_owned());
        }
        self
    }
}
