//! The mark of a sorted head: a thin `^` (ascending, pointing up) or `v` (descending, pointing down), drawn as TEXT like the title of the head.
//!
//! Pattern: Value object with checked defaults – the two marks are text objects the caller may replace (a person's language or style); a text that is
//! empty, too long or holds a control character falls back to the default, so a client string never breaks the head.

use crate::grid::SortOrder;
use fs_core_characters::is_format_character;

/// The default mark of an ascending sort: a thin caret, pointing up.
pub const ASCENDING: &str = "^";
/// The default mark of a descending sort: a thin `v`, pointing down.
pub const DESCENDING: &str = "v";
/// The most characters a mark may have.
pub const MARK_MOST: usize = 4;

/// The two marks of a sorted head (the optional slots `sort-mark-ascending` and `sort-mark-descending` of the block `grid`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SortMarks {
    ascending: String,
    descending: String,
}

impl Default for SortMarks {
    fn default() -> Self {
        Self {
            ascending: ASCENDING.to_owned(),
            descending: DESCENDING.to_owned(),
        }
    }
}

fn checked(text: Option<&str>, default: &str) -> String {
    match text {
        Some(t)
            if !t.is_empty()
                && t.chars().count() <= MARK_MOST
                && !t.chars().any(|c| c.is_control() || is_format_character(c)) =>
        {
            t.to_owned()
        }
        _ => default.to_owned(),
    }
}

impl SortMarks {
    /// The marks from the two text objects the grid node gives (none or a refused text = the default of that mark).
    pub fn from_texts(ascending: Option<&str>, descending: Option<&str>) -> Self {
        Self {
            ascending: checked(ascending, ASCENDING),
            descending: checked(descending, DESCENDING),
        }
    }

    /// The mark to draw for a column sorted in this order.
    pub fn mark(&self, order: SortOrder) -> &str {
        match order {
            SortOrder::Ascending => &self.ascending,
            SortOrder::Descending => &self.descending,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_marks_are_a_thin_caret_up_and_a_v_down() {
        let marks = SortMarks::default();
        assert_eq!(marks.mark(SortOrder::Ascending), "^");
        assert_eq!(marks.mark(SortOrder::Descending), "v");
    }

    #[test]
    fn a_given_text_replaces_the_mark_and_a_bad_one_falls_back() {
        let marks = SortMarks::from_texts(Some("up"), Some(""));
        assert_eq!(marks.mark(SortOrder::Ascending), "up");
        assert_eq!(marks.mark(SortOrder::Descending), "v");
        let long = SortMarks::from_texts(Some("12345"), Some("a\nb"));
        assert_eq!(long, SortMarks::default());
        let bidi = SortMarks::from_texts(Some("\u{202E}^"), Some("v\u{200B}"));
        assert_eq!(bidi, SortMarks::default());
    }
}
