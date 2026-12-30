//! The caps of the settings of compose: how many field rows, list items and fact rows one block takes. The defaults are data a profile may
//! change; each cap has a ceiling in the code that the builder applies.
//!
//! Pattern: Value object with checked builders (clamped to a code ceiling).
//!
//! Written with AI help (Claude Sonnet 5.5).

use super::settings::ComposeSettings;

pub(super) const FIELDS_DEFAULT: usize = 64;
/// The ceiling of the field rows of a detail page.
pub const FIELDS_CODE_CEILING: usize = 1024;
pub(super) const ITEMS_DEFAULT: usize = 200;
/// The ceiling of the items of a record list.
pub const ITEMS_CODE_CEILING: usize = 4096;
/// The ceiling of the cells of one table (rows times columns); the rows are cut first.
pub const CELLS_CODE_CEILING: usize = 65_536;
pub(super) const FACTS_DEFAULT: usize = 16;
/// The ceiling of the fact rows of a tile.
pub const FACTS_CODE_CEILING: usize = 256;

impl ComposeSettings {
    /// With at most `count` field rows on a detail page, at least 1 and at most [`FIELDS_CODE_CEILING`]. Default: 64.
    #[must_use]
    pub fn with_max_fields(mut self, count: usize) -> Self {
        self.max_fields = count.clamp(1, FIELDS_CODE_CEILING);
        self
    }

    /// With at most `count` items in a record list, at least 1 and at most [`ITEMS_CODE_CEILING`]. Default: 200.
    #[must_use]
    pub fn with_max_items(mut self, count: usize) -> Self {
        self.max_items = count.clamp(1, ITEMS_CODE_CEILING);
        self
    }

    /// With at most `count` fact rows on a tile, at least 1 and at most [`FACTS_CODE_CEILING`]. Default: 16.
    #[must_use]
    pub fn with_max_facts(mut self, count: usize) -> Self {
        self.max_facts = count.clamp(1, FACTS_CODE_CEILING);
        self
    }
}
