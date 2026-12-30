//! The English words of the head menu when no shared text gives them.
//!
//! Pattern: Lookup table of defaults.
//!
//! Written with AI help (Claude Sonnet 5.5).

/// The English words of the head menu when no shared text gives them (a key without a word is its own text, never blank).
pub(super) fn default_word(key: &str) -> &str {
    match key {
        "head-menu-sort-ascending" => "Sort ascending",
        "head-menu-sort-descending" => "Sort descending",
        "head-menu-best-fit" => "Best fit",
        "head-menu-reset" => "Reset layout",
        "head-menu-more" => "More columns",
        other => other,
    }
}
