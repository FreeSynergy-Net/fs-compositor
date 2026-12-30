//! Rows of the grid copy menu: the entries in order, the cut-list note, the seat.
//!
//! Pattern: Table of cases – each row names one rule of the copy menu.

use super::*;

fn words() -> CopyWords {
    CopyWords {
        cell: "Copy cell".into(),
        row: "Copy row".into(),
        column: "Copy column".into(),
        column_cut: "Copy column (shown lines only)".into(),
    }
}

#[test]
fn the_entries_are_cell_row_column_and_a_machine_seat_gets_none() {
    let got = copy_entries(&words(), false, true);
    let kinds: Vec<CopyKind> = got.iter().map(|e| e.kind).collect();
    assert_eq!(kinds, [CopyKind::Cell, CopyKind::Row, CopyKind::Column]);
    assert_eq!(got[0].line, "Copy cell");
    assert_eq!(
        copy_entries(&words(), false, false),
        Vec::<CopyEntry>::new()
    );
}

#[test]
fn a_cut_list_says_a_column_copy_holds_only_the_shown_lines() {
    let got = copy_entries(&words(), true, true);
    assert!(!got[0].cut);
    assert_eq!(got[1].line, "Copy row");
    assert_eq!(got[2].line, "Copy column (shown lines only)");
    assert!(!copy_entries(&words(), false, true)[2].cut);
}
