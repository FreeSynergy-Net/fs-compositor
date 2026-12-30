//! Rows of the copy text: the one checker, the joins and the secret cells.
//!
//! Pattern: Table of cases – each row names one rule of the copy and proves it on a small value.

use super::*;

fn cells(values: &[Option<&str>]) -> Vec<Option<String>> {
    values.iter().map(|v| v.map(str::to_owned)).collect()
}

#[test]
fn a_tab_newline_or_return_inside_a_value_becomes_a_space() {
    assert_eq!(clean("a\tb\nc\r\nd"), "a b c  d");
}

#[test]
fn control_and_format_characters_are_dropped() {
    assert_eq!(
        clean("a\u{202E}b\u{200B}c\u{00AD}d\u{FEFF}e\u{0007}f"),
        "abcdef"
    );
    assert_eq!(clean("plain text, äöü ✓"), "plain text, äöü ✓");
}

#[test]
fn cells_are_joined_by_a_tab_and_rows_by_a_newline() {
    let rows = vec![
        cells(&[Some("one"), Some("two")]),
        cells(&[Some("three"), Some("four")]),
    ];
    assert_eq!(join(&rows), "one\ttwo\nthree\tfour");
    assert_eq!(join(&[]), "", "nothing composed, nothing copied");
}

#[test]
fn a_secret_cell_leaves_the_text_and_a_row_of_only_secrets_is_no_line() {
    let rows = vec![
        cells(&[Some("anna"), None, Some("a@b.c")]),
        cells(&[None, None]),
        cells(&[Some("bob"), None, Some("b@b.c")]),
    ];
    assert_eq!(join(&rows), "anna\ta@b.c\nbob\tb@b.c");
}
