//! The copy entries of a grid menu: which entries a place gets (cell, row, column), their words (text objects), the note of a cut list, and no entry
//! for an AI or machine seat. The text that is copied is made by [`crate::grid_copy`] (one checker); the clipboard write is an engine port.
//!
//! Pattern: Builder – a pure function over the words and two facts (the list is cut, the seat is human) gives the ordered entries; the compositor adds
//! them to the menu of the place and binds the action.
//!
//! Written with AI help (Claude Sonnet 5.5).

/// What an entry copies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyKind {
    /// The one cell under the pointer.
    Cell,
    /// Its row.
    Row,
    /// Its column.
    Column,
}

/// The words of the entries, text objects the caller resolves (translatable). `column_cut` is the WHOLE line of a column copy on a cut list ("Copy
/// column (shown lines only)"), so a translation orders the words as its language needs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CopyWords {
    /// "Copy cell".
    pub cell: String,
    /// "Copy row".
    pub row: String,
    /// "Copy column".
    pub column: String,
    /// "Copy column (shown lines only)": the whole line when the list is cut.
    pub column_cut: String,
}

/// One entry of the copy menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CopyEntry {
    /// What the entry copies.
    pub kind: CopyKind,
    /// The line to draw, one text object: on a cut list the column line says the copy holds only the shown lines (a row or a cell copy is the same either way).
    pub line: String,
    /// The list is cut: the copy holds only the lines the grid shows now.
    pub cut: bool,
}

/// The copy entries of a menu: cell, row, column, in this order. An AI or machine seat (`human` false) gets none. `cut` says the list is longer than
/// the lines shown (a column copy then holds only the shown lines), so the column line is the word of a cut list.
#[must_use]
pub fn copy_entries(words: &CopyWords, cut: bool, human: bool) -> Vec<CopyEntry> {
    if !human {
        return Vec::new();
    }
    [
        (CopyKind::Cell, &words.cell, &words.cell),
        (CopyKind::Row, &words.row, &words.row),
        (CopyKind::Column, &words.column, &words.column_cut),
    ]
    .into_iter()
    .map(|(kind, whole, shown)| {
        // only a column copy depends on the cut: a cell or a row is whole either way
        let cut_line = cut && kind == CopyKind::Column;
        CopyEntry {
            kind,
            line: if cut_line { shown } else { whole }.clone(),
            cut: cut_line,
        }
    })
    .collect()
}

#[cfg(test)]
mod tests;
