//! The bounds of one reading: the byte ceiling and the counts of pages, places, nesting and so on. They are data (a caller may lower
//! them) under code ceilings (a caller can never raise them above).
//!
//! Pattern: Value object with a checked constructor path (`check`).
//!
//! Written with AI help (Claude Sonnet 5.5).

use super::code::{DescriptionCode, DescriptionRefusal};
use fs_core_code::Coded;

/// Code ceiling of the input size in bytes.
pub const INPUT_BYTES_CEILING: usize = 8 * 1024 * 1024;
/// Code ceiling of the pages of one description.
pub const PAGES_CEILING: u32 = 256;
/// Code ceiling of all places of one description.
pub const PLACES_CEILING: u32 = 4096;
/// Code ceiling of the nesting of places and menu lines.
pub const NESTING_CEILING: u32 = 16;
/// Code ceiling of the actions.
pub const ACTIONS_CEILING: u32 = 2048;
/// Code ceiling of all menu lines.
pub const MENU_LINES_CEILING: u32 = 4096;
/// Code ceiling of the sources.
pub const SOURCES_CEILING: u32 = 64;
/// Code ceiling of the message rows.
pub const MESSAGES_CEILING: u32 = 16384;
/// Code ceiling of the nesting of the `[sample]` section.
pub const SAMPLE_DEPTH_CEILING: u32 = 32;
/// The most rows of the lists that have no limit of their own (`requires`, `view`, `view.order`, `bind`, `set`).
pub const OTHER_ROWS_CEILING: u32 = 256;

/// The bounds of one reading. Every value is at least 1 and at most its ceiling (`check`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadLimits {
    /// The longest input in bytes.
    pub input_bytes: usize,
    /// The most pages.
    pub pages: u32,
    /// The most places, all pages together, frames included.
    pub places: u32,
    /// The deepest nesting of places and of menu lines.
    pub nesting: u32,
    /// The most actions.
    pub actions: u32,
    /// The most menu lines, nested ones included.
    pub menu_lines: u32,
    /// The most sources.
    pub sources: u32,
    /// The most message rows.
    pub messages: u32,
    /// The deepest nesting of the `[sample]` section.
    pub sample_depth: u32,
}

impl Default for ReadLimits {
    /// The standard bounds: about a tenth of the ceilings, far above the largest real description (1,709 message rows in all 83).
    fn default() -> Self {
        Self {
            input_bytes: 1024 * 1024,
            pages: 64,
            places: 1024,
            nesting: 8,
            actions: 512,
            menu_lines: 1024,
            sources: 16,
            messages: 4096,
            sample_depth: 8,
        }
    }
}

fn bound(what: &str, value: u64, ceiling: u64) -> Result<(), DescriptionRefusal> {
    if value == 0 || value > ceiling {
        return Err(Coded::new(DescriptionCode::LimitsBad)
            .with_text("what", what)
            .with_number("value", value)
            .with_number("ceiling", ceiling));
    }
    Ok(())
}

impl ReadLimits {
    /// Checks every value against its code ceiling.
    ///
    /// # Errors
    /// `limits-bad` (with `what`, `value`, `ceiling`) for the first value that is 0 or above its ceiling.
    pub fn check(self) -> Result<Self, DescriptionRefusal> {
        bound(
            "input-bytes",
            self.input_bytes as u64,
            INPUT_BYTES_CEILING as u64,
        )?;
        bound("pages", self.pages.into(), PAGES_CEILING.into())?;
        bound("places", self.places.into(), PLACES_CEILING.into())?;
        bound("nesting", self.nesting.into(), NESTING_CEILING.into())?;
        bound("actions", self.actions.into(), ACTIONS_CEILING.into())?;
        bound(
            "menu-lines",
            self.menu_lines.into(),
            MENU_LINES_CEILING.into(),
        )?;
        bound("sources", self.sources.into(), SOURCES_CEILING.into())?;
        bound("messages", self.messages.into(), MESSAGES_CEILING.into())?;
        bound(
            "sample-depth",
            self.sample_depth.into(),
            SAMPLE_DEPTH_CEILING.into(),
        )?;
        Ok(self)
    }
}
