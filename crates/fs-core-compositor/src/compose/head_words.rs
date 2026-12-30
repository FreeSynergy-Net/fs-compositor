//! The words of the head menu and of the copy menu of a cell: the shared text of a key, else the English default (never a blank line).
//! The lines of the copy menu are built here too.
//!
//! Pattern: Lookup table of defaults.
//!
//! Written with AI help (Claude Sonnet 5.5).

use super::build::Build;
use super::head_menu::{HeadAction, HeadMenu, MenuLine};
use fs_core_compositor_component::grid_copy_menu::{CopyWords, copy_entries};

impl Build<'_> {
    /// The lines of the copy menu of a cell (the text of each copy is built here only to decide whether the line works: the rows are capped by
    /// the window, so three small builds cost no more than the draw of the menu): copy the cell, its row, its column. A line whose copy is empty (a secret cell, no row) does nothing.
    pub(super) fn copy_lines(
        &self,
        menu: &HeadMenu,
        facts: &super::columns::TableFacts,
        row: &str,
    ) -> Vec<MenuLine> {
        let words = CopyWords {
            cell: self.head_word("cell-menu-copy-cell"),
            row: self.head_word("cell-menu-copy-row"),
            column: self.head_word("cell-menu-copy-column"),
            column_cut: self.head_word("cell-menu-copy-column-cut"),
        };
        // a table cut at the cap copies the shown lines only: the column line says so (one text object, the whole line)
        copy_entries(&words, facts.copy.cut, self.person)
            .into_iter()
            .map(|entry| {
                let scope = entry.kind;
                MenuLine {
                    label: entry.line,
                    action: facts.copy_text(row, &menu.field, scope).map(|_| {
                        HeadAction::Copy(
                            menu.place.clone(),
                            row.to_owned(),
                            menu.field.clone(),
                            scope,
                        )
                    }),
                    on: false,
                    divider: false,
                    stays_open: false,
                }
            })
            .collect()
    }

    /// The text of a line word: the shared text, else the key itself (never blank).
    pub(super) fn head_word(&self, key: &str) -> String {
        crate::description::Name::parse(key)
            .and_then(|name| {
                self.settings
                    .shared_texts
                    .lookup(&name, &self.settings.language)
                    .map(str::to_owned)
            })
            .unwrap_or_else(|| super::head_words::default_word(key).to_owned())
    }
}

/// The English words of the head menu when no shared text gives them (a key without a word is its own text, never blank).
pub(super) fn default_word(key: &str) -> &str {
    match key {
        "head-menu-sort-ascending" => "Sort ascending",
        "head-menu-sort-descending" => "Sort descending",
        "head-menu-best-fit" => "Best fit",
        "head-menu-reset" => "Reset layout",
        "cell-menu-copy-cell" => "Copy cell",
        "cell-menu-copy-row" => "Copy row",
        "cell-menu-copy-column" => "Copy column",
        "cell-menu-copy-column-cut" => "Copy column (shown lines only)",
        "head-menu-more" => "More columns",
        other => other,
    }
}
