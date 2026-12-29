//! The records of a form as the pages the compositor reads (TOML text): `[[record]]` rows, the flag `partial`, and the label keys.
//!
//! Pattern: Builder (rows in, bounded TOML pages out; the text is made by the TOML writer, never by pasting).
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::ports::ObjectRow;

/// The text of one page of `rows`; `partial` marks the page as cut (rows are left out by a bound).
pub(crate) fn page_text(rows: &[ObjectRow], partial: bool) -> String {
    let mut table = toml::Table::new();
    if partial {
        table.insert("partial".to_owned(), toml::Value::Boolean(true));
    }
    let records: Vec<toml::Value> = rows
        .iter()
        .map(|row| {
            let mut record = toml::Table::new();
            for (name, text) in &row.values {
                // a field named `id` would shadow the reference of the record: the reference wins
                if name != "id" {
                    record.insert(name.clone(), toml::Value::String(text.clone()));
                }
            }
            record.insert("id".to_owned(), toml::Value::String(row.id.clone()));
            toml::Value::Table(record)
        })
        .collect();
    if !records.is_empty() {
        table.insert("record".to_owned(), toml::Value::Array(records));
    }
    table.to_string()
}

/// How many of the first `rows` fit into a page of at most `max_bytes` (always measured as a cut page, which carries the flag `partial`, so the last page of a cut read stays inside the bound too): the
/// longest prefix, found by halving, so a page of n rows is written about log n times and never once per row.
pub(crate) fn rows_fitting(rows: &[ObjectRow], max_bytes: usize) -> usize {
    if page_text(rows, true).len() <= max_bytes {
        return rows.len();
    }
    let (mut fits, mut over) = (0_usize, rows.len());
    while over - fits > 1 {
        let middle = fits + (over - fits) / 2;
        if page_text(&rows[..middle], true).len() <= max_bytes {
            fits = middle;
        } else {
            over = middle;
        }
    }
    fits
}
