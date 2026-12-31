//! The text of a copy from a grid: what the person's right click "copy" puts on the clipboard. Only text that was composed for the window is
//! copied (the cells as drawn); a cell is cleaned by ONE checker ([`clean`]), the cells of a row are joined by a tab and the rows by a newline, so
//! a spreadsheet takes the text as cells. Secret cells are never part of it: the caller passes them as `None` and they leave a copy of a column or
//! a row (a copy of that single cell is empty).
//!
//! The format characters (Unicode category Cf, bidi controls, zero-width marks) are the ONE list of the core (`fs-core-characters`), not a list here.
//!
//! Pattern: Pure functions over text (the caller says which cells; this module only cleans and joins).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_characters::is_format_character;

/// The value of one cell as it is copied: a tab, a newline, a carriage return, the next line (U+0085) or the line and paragraph separators
/// (U+2028, U+2029) inside it becomes one space (so it cannot break the table), every
/// other control character and every format character is dropped.
#[must_use]
pub fn clean(value: &str) -> String {
    value
        .chars()
        .filter_map(|c| match c {
            '\t' | '\n' | '\r' | '\u{0085}' | '\u{2028}' | '\u{2029}' => Some(' '),
            c if c.is_control() || is_format_character(c) => None,
            c => Some(c),
        })
        .collect()
}

/// The text of rows of cells: a secret cell (`None`) leaves its row's text (no empty field is left in its place), the cells of a row are joined by
/// a tab, the rows by a newline; a row without any cell left is not a line. No trailing newline.
#[must_use]
pub fn join(rows: &[Vec<Option<String>>]) -> String {
    rows.iter()
        .map(|row| {
            row.iter()
                .flatten()
                .map(|cell| clean(cell))
                .collect::<Vec<_>>()
                .join("\t")
        })
        .zip(rows)
        .filter(|(_, row)| row.iter().any(Option::is_some))
        .map(|(line, _)| line)
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests;
