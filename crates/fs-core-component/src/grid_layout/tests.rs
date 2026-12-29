use super::*;

fn column(id: Option<&str>, label: &str) -> GridColumn {
    GridColumn {
        id: id.map(str::to_owned),
        ..GridColumn::new(label)
    }
}

fn grid() -> Grid {
    Grid {
        columns: vec![
            column(Some("name"), "Name"),
            column(Some("version"), "Version"),
            column(None, "Notes"),
            column(Some("size"), "Size"),
        ],
        rows: vec![GridRow {
            key: "r1".into(),
            cells: vec!["fs-a".into(), "0.1.0".into(), "n".into(), "12".into()],
            current: true,
            ..GridRow::default()
        }],
        count: Some(40),
        offset: 5,
        headless: true,
        ..Grid::default()
    }
}

fn labels(grid: &Grid) -> Vec<&str> {
    grid.columns.iter().map(|c| c.label.as_str()).collect()
}

#[test]
fn an_empty_layout_changes_nothing() {
    assert_eq!(GridLayout::default().apply(&grid()), grid());
}

#[test]
fn a_hidden_column_is_gone_with_its_cells() {
    let seen = GridLayout::default().hide("version").apply(&grid());
    assert_eq!(labels(&seen), ["Name", "Notes", "Size"]);
    assert_eq!(seen.rows[0].cells, ["fs-a", "n", "12"]);
    let back = GridLayout::default().hide("version").show("version");
    assert_eq!(back.apply(&grid()), grid());
}

#[test]
fn moved_columns_come_first_in_the_order_of_the_layout_and_the_rest_follow() {
    let seen = GridLayout::default()
        .move_to("size", 0)
        .move_to("version", 1)
        .apply(&grid());
    assert_eq!(labels(&seen), ["Size", "Version", "Name", "Notes"]);
    assert_eq!(seen.rows[0].cells, ["12", "0.1.0", "fs-a", "n"]);
    // the rest of the grid is as it was
    assert_eq!(
        (seen.count, seen.offset, seen.headless),
        (Some(40), 5, true)
    );
    assert!(seen.rows[0].current);
}

#[test]
fn a_place_past_the_end_is_the_end() {
    let layout = GridLayout::default()
        .widen("name", ColumnWidth::Auto)
        .move_to("size", 99);
    assert_eq!(layout.columns.last().map(|c| c.id.as_str()), Some("size"));
}

#[test]
fn a_width_set_by_the_person_wins_and_a_column_without_an_id_is_left_alone() {
    let layout = GridLayout::default().widen("size", ColumnWidth::Fixed(80));
    let seen = layout.apply(&grid());
    assert_eq!(seen.columns[3].width, ColumnWidth::Fixed(80));
    assert_eq!(seen.columns[2].width, ColumnWidth::Auto);
    // an id the grid does not have changes nothing
    assert_eq!(GridLayout::default().hide("nope").apply(&grid()), grid());
}

#[test]
fn a_layout_that_names_a_column_twice_uses_the_first_entry() {
    let layout = GridLayout {
        columns: vec![
            ColumnSetting::new("size"),
            ColumnSetting::new("name"),
            ColumnSetting::new("size"),
        ],
    };
    assert_eq!(
        labels(&layout.apply(&grid())),
        ["Size", "Name", "Version", "Notes"]
    );
}

#[test]
fn a_layout_keeps_at_most_the_most_entries() {
    let mut layout = GridLayout::default();
    for at in 0..MOST_ENTRIES + 5 {
        layout = layout.hide(&format!("c{at}"));
    }
    assert_eq!(layout.columns.len(), MOST_ENTRIES);
}

#[test]
fn the_text_form_round_trips() {
    let layout = GridLayout::default()
        .move_to("size", 0)
        .hide("version")
        .widen("name", ColumnWidth::Fixed(120))
        .widen("notes", ColumnWidth::Share(2));
    let text = layout.to_text();
    assert_eq!(
        text,
        "size\nversion hidden\nname width=120\nnotes share=2\n"
    );
    assert_eq!(GridLayout::parse(&text), Ok(layout));
    assert_eq!(GridLayout::parse(""), Ok(GridLayout::default()));
}

#[test]
fn the_reader_refuses_what_it_does_not_know() {
    use LayoutProblem::{BadId, BadWord, TooLong, TooMany, Twice};
    assert_eq!(GridLayout::parse("Name"), Err(BadId));
    assert_eq!(GridLayout::parse("a b"), Err(BadWord));
    assert_eq!(GridLayout::parse("a width=-1"), Err(BadWord));
    assert_eq!(GridLayout::parse("a width=70000"), Err(BadWord));
    assert_eq!(GridLayout::parse("a\na hidden"), Err(Twice));
    let many = (0..=MOST_ENTRIES).fold(String::new(), |mut all, n| {
        all.push('c');
        all.push_str(&n.to_string());
        all.push('\n');
        all
    });
    assert_eq!(GridLayout::parse(&many), Err(TooMany));
    assert_eq!(GridLayout::parse(&"a".repeat(TEXT_MOST + 1)), Err(TooLong));
    assert_eq!(GridLayout::parse(&"a".repeat(33)), Err(BadId));
}
