//! Rows of the steps: `move_by` over the columns a person sees, and `best_fit` inside the bounds of a column.
//!
//! Pattern: Table of cases – each row names one rule of the steps and proves it on the small grid of the parent rows.

use super::{grid, labels};
use crate::grid_layout::{apply, best_fit, best_fit_all, hide, move_by, reset, show};
use fs_object_grid_layout::{ColumnWidth, GridLayout};

#[test]
fn a_column_moves_by_steps_and_stops_at_both_ends() {
    let g = grid();
    let none = GridLayout::default();
    let once = move_by(&none, &g, "size", -1);
    assert_eq!(
        labels(&apply(&once, &g)),
        ["Name", "Version", "Size", "Notes"]
    );
    let far = move_by(&none, &g, "size", -99);
    assert_eq!(
        labels(&apply(&far, &g)),
        ["Size", "Name", "Version", "Notes"]
    );
    let end = move_by(&none, &g, "name", 99);
    assert_eq!(
        labels(&apply(&end, &g)),
        ["Version", "Notes", "Size", "Name"]
    );
    let gone = move_by(&none, &g, "nope", 1);
    assert_eq!(
        labels(&apply(&gone, &g)),
        ["Name", "Version", "Notes", "Size"]
    );
}

#[test]
fn best_fit_sets_the_measured_width_inside_the_bounds_of_the_column() {
    let mut g = grid();
    g.columns[1].max_width = Some(120);
    let none = GridLayout::default();
    let width = |layout: &GridLayout, at: usize| apply(layout, &g).columns[at].width;
    assert_eq!(
        width(&best_fit(&none, &g, "name", 200), 0),
        ColumnWidth::Fixed(200)
    );
    assert_eq!(
        width(&best_fit(&none, &g, "version", 500), 1),
        ColumnWidth::Fixed(120)
    );
    assert_eq!(
        width(&best_fit(&none, &g, "name", 3), 0),
        ColumnWidth::Fixed(40)
    );
    assert_eq!(apply(&best_fit(&none, &g, "nope", 90), &g), g);
}

#[test]
fn a_step_over_a_hidden_column_still_shows_a_change() {
    let g = grid();
    let hidden = hide(&GridLayout::default(), &g, "version");
    let left = move_by(&hidden, &g, "notes", -1);
    assert_eq!(labels(&apply(&left, &g)), ["Notes", "Name", "Size"]);
    let right = move_by(&hidden, &g, "name", 1);
    assert_eq!(labels(&apply(&right, &g)), ["Notes", "Name", "Size"]);
    let shown = show(&right, &g, "version");
    assert_eq!(
        labels(&apply(&shown, &g)),
        ["Version", "Notes", "Name", "Size"]
    );
}

#[test]
fn reset_is_the_empty_layout_with_an_empty_text() {
    let g = grid();
    let changed = hide(&GridLayout::default(), &g, "version");
    assert_ne!(changed, reset());
    assert_eq!(reset().to_text(), "");
    assert_eq!(apply(&reset(), &g), g);
}

#[test]
fn best_fit_of_all_columns_sets_every_measured_one_inside_its_bounds() {
    let g = grid();
    let got = best_fit_all(
        &GridLayout::default(),
        &g,
        &[("name", 120), ("size", 5), ("nope", 90)],
    );
    let seen = apply(&got, &g);
    assert_eq!(seen.columns[0].width, ColumnWidth::Fixed(120));
    assert_eq!(seen.columns[3].width, ColumnWidth::Fixed(40));
    assert_eq!(seen.columns[1].width, ColumnWidth::Auto);
}
