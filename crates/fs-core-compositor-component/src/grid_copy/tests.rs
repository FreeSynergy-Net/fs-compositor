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

#[test]
fn the_line_and_paragraph_separators_become_a_space() {
    assert_eq!(clean("a\u{2028}b\u{2029}c\u{0085}d"), "a b c d");
}

#[test]
fn every_format_range_is_dropped() {
    for c in [
        '\u{00AD}',
        '\u{0600}',
        '\u{0605}',
        '\u{061C}',
        '\u{06DD}',
        '\u{070F}',
        '\u{0890}',
        '\u{08E2}',
        '\u{180E}',
        '\u{200B}',
        '\u{200F}',
        '\u{202A}',
        '\u{202E}',
        '\u{2060}',
        '\u{2064}',
        '\u{2066}',
        '\u{206F}',
        '\u{FEFF}',
        '\u{FFF9}',
        '\u{FFFB}',
        '\u{110BD}',
        '\u{110CD}',
        '\u{13430}',
        '\u{1343F}',
        '\u{1BCA0}',
        '\u{1BCA3}',
        '\u{1D173}',
        '\u{1D17A}',
        '\u{E0001}',
        '\u{E0020}',
        '\u{E007F}',
    ] {
        assert_eq!(clean(&format!("a{c}b")), "ab", "U+{:04X}", u32::from(c));
    }
    assert_eq!(
        clean("a\u{200A}b"),
        "a\u{200A}b",
        "a hair space is no format character"
    );
}
