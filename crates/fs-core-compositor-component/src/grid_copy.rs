//! The text of a copy from a grid: what the person's right click "copy" puts on the clipboard. Only text that was composed for the window is
//! copied (the cells as drawn); a cell is cleaned by ONE checker ([`clean`]), the cells of a row are joined by a tab and the rows by a newline, so
//! a spreadsheet takes the text as cells. Secret cells are never part of it: the caller passes them as `None` and they leave a copy of a column or
//! a row (a copy of that single cell is empty).
//!
//! Pattern: Pure functions over text (the caller says which cells; this module only cleans and joins).
//!
//! Written with AI help (Claude Sonnet 5.5).

/// A format character: Unicode general category Cf (bidi controls, zero-width marks, the soft hyphen, the byte order mark, the tag characters).
/// The list is the complete set of category Cf of Unicode 16.0 (`DerivedGeneralCategory.txt`); a new Unicode version that adds a Cf character
/// adds it here (the row `every_format_range_is_dropped` names each range).
#[must_use]
pub fn is_format(c: char) -> bool {
    matches!(
        c,
        '\u{00AD}'
            | '\u{0600}'..='\u{0605}'
            | '\u{061C}'
            | '\u{06DD}'
            | '\u{070F}'
            | '\u{0890}'..='\u{0891}'
            | '\u{08E2}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{206F}'
            | '\u{FEFF}'
            | '\u{FFF9}'..='\u{FFFB}'
            | '\u{110BD}'
            | '\u{110CD}'
            | '\u{13430}'..='\u{1343F}'
            | '\u{1BCA0}'..='\u{1BCA3}'
            | '\u{1D173}'..='\u{1D17A}'
            | '\u{E0001}'
            | '\u{E0020}'..='\u{E007F}'
    )
}

/// The value of one cell as it is copied: a tab, a newline, a carriage return, the next line (U+0085) or the line and paragraph separators
/// (U+2028, U+2029) inside it becomes one space (so it cannot break the table), every
/// other control character and every format character is dropped.
#[must_use]
pub fn clean(value: &str) -> String {
    value
        .chars()
        .filter_map(|c| match c {
            '\t' | '\n' | '\r' | '\u{0085}' | '\u{2028}' | '\u{2029}' => Some(' '),
            c if c.is_control() || is_format(c) => None,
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
