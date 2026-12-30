//! The layout a person set for a grid is applied before the table is built: hidden columns are gone, the others stand in the order of the
//! layout, the cells and the selected row follow; a layout that cannot be read leaves the grid as the program made it and says so in a note.
//!
//! Pattern: Example-based rows over the pure function `compose`.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;
mod table_support;

use compose_support::Case;
use fs_core_compositor::compose::{ComposeSettings, NoteCode, compose};
use fs_core_compositor::description::{KnownBlocks, ReadLimits, read_description};
use fs_core_engine::{NodeState, SlotValue, StateFlag};
use fs_object_grid_layout::GridKey;
use table_support::{BLOCKS, DESCRIPTION, RECORDS, case, find, label, list_of};

/// The key of the grid `tasks` of the description of the table case: program, frontend, grid.
const KEY: &str = "net.freesynergy.Tasks/table-record/tasks";

fn key(text: &str) -> GridKey {
    GridKey::parse(text).unwrap()
}

fn named_grid() -> Case {
    let mut case = case();
    let described = DESCRIPTION.replace(
        "block = \"table\"\nsource = 1\n",
        "block = \"table\"\nsource = 1\nset = { grid = \"tasks\" }\n",
    );
    let known = KnownBlocks::from_names(BLOCKS).unwrap();
    case.description = read_description(&described, &known, ReadLimits::default()).unwrap();
    case
}

fn columns_and_rows(case: &Case) -> (Vec<String>, Vec<Vec<String>>) {
    let composed = compose(&case.input()).unwrap();
    let table = find(&composed.scene().root, "table").expect("the table node");
    let columns = list_of(table, "columns").iter().map(label).collect();
    let rows = list_of(table, "rows")
        .iter()
        .map(|row| list_of(row, "cells").iter().map(label).collect())
        .collect();
    (columns, rows)
}

#[test]
fn a_layout_hides_and_moves_the_columns_and_the_cells_follow() {
    let mut case = named_grid();
    case.settings =
        ComposeSettings::standard().with_grid_layout(&key(KEY), "progress\ndue hidden\n");
    let (columns, rows) = columns_and_rows(&case);
    assert_eq!(
        columns,
        ["progress", "title"],
        "named first, the rest after"
    );
    assert_eq!(rows[0], ["40", "Buy bread"]);
    assert_eq!(rows[2], ["0", "Water plants"]);
}

#[test]
fn the_selected_row_is_still_the_row_of_its_record_after_the_layout() {
    let mut case = named_grid();
    case.settings = ComposeSettings::standard().with_grid_layout(&key(KEY), "progress\n");
    case.menu.selection = Some(
        fs_core_value::Reference::parse("urn:uuid:0190a000-0000-7000-8000-00000000a002").unwrap(),
    );
    let composed = compose(&case.input()).unwrap();
    let table = find(&composed.scene().root, "table").expect("the table node");
    let rows = list_of(table, "rows");
    let selected = NodeState::default().with(StateFlag::Selected);
    assert_eq!(rows[1].state, selected, "the second record is selected");
    assert_ne!(rows[0].state, selected, "the first is not");
    assert!(matches!(
        list_of(&rows[1], "cells")[0].slots[0].value,
        SlotValue::Text(_)
    ));
}

#[test]
fn without_a_layout_or_a_grid_name_the_table_is_as_the_program_made_it() {
    let program = ["title", "due", "progress"];
    let (columns, _) = columns_and_rows(&named_grid());
    assert_eq!(columns, program, "no layout set");
    let mut unnamed = case();
    unnamed.settings = ComposeSettings::standard().with_grid_layout(&key(KEY), "progress hidden\n");
    let (columns, _) = columns_and_rows(&unnamed);
    assert_eq!(
        columns, program,
        "the block names no grid: no layout applies"
    );
    let mut other = named_grid();
    other.settings = ComposeSettings::standard().with_grid_layout(
        &key("net.freesynergy.Tasks/another-frontend/tasks"),
        "progress hidden\n",
    );
    let (columns, _) = columns_and_rows(&other);
    assert_eq!(columns, program, "a layout of another frontend is not used");
}

#[test]
fn a_layout_that_cannot_be_read_leaves_the_grid_and_says_so() {
    let mut case = named_grid();
    case.settings = ComposeSettings::standard().with_grid_layout(&key(KEY), "Progress hidden\n");
    let (columns, _) = columns_and_rows(&case);
    assert_eq!(columns, ["title", "due", "progress"]);
    let composed = compose(&case.input()).unwrap();
    let unreadable: Vec<_> = composed
        .notes()
        .iter()
        .filter(|note| note.code() == NoteCode::LayoutUnreadable)
        .collect();
    assert_eq!(unreadable.len(), 1, "one note: {unreadable:?}");
    assert_eq!(unreadable[0].code().as_str(), "layout-unreadable");
}

#[test]
fn a_layout_may_hide_every_column_and_the_rows_stay() {
    let mut case = named_grid();
    case.settings = ComposeSettings::standard()
        .with_grid_layout(&key(KEY), "title hidden\ndue hidden\nprogress hidden\n");
    let (columns, rows) = columns_and_rows(&case);
    assert!(columns.is_empty(), "no column is left: {columns:?}");
    assert_eq!(rows.len(), 3, "the rows stay");
    assert!(rows.iter().all(Vec::is_empty), "without cells");
}

#[test]
fn a_host_cannot_hand_in_unbounded_layouts() {
    let mut settings = ComposeSettings::standard();
    for number in 0..80 {
        settings = settings.with_grid_layout(&key(&format!("p/f/g{number}")), "title\n");
    }
    settings = settings.with_grid_layout(&key("p/f/g0"), "due\n");
    let mut case = named_grid();
    case.settings = settings.with_grid_layout(&key(KEY), "progress hidden\n");
    let (columns, _) = columns_and_rows(&case);
    assert_eq!(
        columns,
        ["title", "due", "progress"],
        "the 65th key is left out, so the layout of the grid is not used"
    );
}

#[test]
fn a_layout_text_over_the_bound_of_a_layout_text_is_left_out() {
    let mut case = named_grid();
    let long = format!("progress hidden\n{}", "#".repeat(9 * 1024));
    case.settings = ComposeSettings::standard().with_grid_layout(&key(KEY), &long);
    let (columns, _) = columns_and_rows(&case);
    assert_eq!(
        columns,
        ["title", "due", "progress"],
        "the text is not kept, so the grid is as the program made it"
    );
}

/// The records of the table case with one more field the block binds no column to (`owner`) and one that no layout can name (`camelCase`).
fn with_extra_fields() -> Case {
    let mut case = named_grid();
    let records = RECORDS.replace(
        "progress = 40\n",
        "progress = 40\nowner = \"anna\"\ncamelCase = \"x\"\n",
    );
    case.forms = compose_support::forms(&records);
    case
}

#[test]
fn a_field_the_block_binds_no_column_to_is_hidden_until_a_layout_adds_it() {
    let program = ["title", "due", "progress"];
    let none = with_extra_fields();
    assert_eq!(columns_and_rows(&none).0, program, "no layout set");
    let mut other = with_extra_fields();
    other.settings = ComposeSettings::standard().with_grid_layout(&key(KEY), "progress\n");
    assert_eq!(
        columns_and_rows(&other).0,
        ["progress", "title", "due"],
        "a layout without an entry for the field leaves it out"
    );
}

#[test]
fn a_layout_adds_a_field_of_the_object_as_a_column_and_the_cells_follow() {
    let mut case = with_extra_fields();
    case.settings = ComposeSettings::standard().with_grid_layout(&key(KEY), "owner\ntitle\n");
    let (columns, rows) = columns_and_rows(&case);
    assert_eq!(columns, ["owner", "title", "due", "progress"]);
    assert_eq!(rows[0], ["anna", "Buy bread", "monday", "40"]);
    assert_eq!(
        rows[1],
        ["", "Call Ben", "friday", "100"],
        "a record without it has an empty cell"
    );
}

#[test]
fn an_added_field_can_be_taken_away_again_and_a_field_no_layout_can_name_is_never_offered() {
    let mut case = with_extra_fields();
    case.settings =
        ComposeSettings::standard().with_grid_layout(&key(KEY), "owner hidden\ncamelcase\n");
    assert_eq!(columns_and_rows(&case).0, ["title", "due", "progress"]);
    let mut named = with_extra_fields();
    named.settings = ComposeSettings::standard().with_grid_layout(&key(KEY), "owner\n");
    let composed = compose(&named.input()).unwrap();
    let missing: Vec<_> = composed
        .notes()
        .iter()
        .filter(|note| note.code() == NoteCode::TextMissing)
        .collect();
    assert_eq!(
        missing.len(),
        1,
        "only the shown field `owner` asks for its text: {missing:?}"
    );
}

#[test]
fn a_sort_by_an_added_field_works() {
    let mut case = with_extra_fields();
    case.settings = ComposeSettings::standard().with_grid_layout(&key(KEY), "owner\n");
    case.menu.sort.insert(
        fs_core_compositor::description::ElementId::parse("block:grid").unwrap(),
        fs_core_compositor::compose::SortChoice {
            field: "owner".to_owned(),
            descending: false,
        },
    );
    let (_, rows) = columns_and_rows(&case);
    assert_eq!(
        rows[0][0], "anna",
        "the record with an owner first, the empty cells last"
    );
}

#[test]
fn a_press_lands_on_the_column_that_is_drawn_there_when_the_layout_gives_widths() {
    let mut case = named_grid();
    case.settings = ComposeSettings::standard().with_grid_layout(&key(KEY), "progress width=200\n");
    let composed = compose(&case.input()).unwrap();
    let table = find(&composed.scene().root, "table").expect("the table node");
    let heads = list_of(table, "columns");
    let labels: Vec<String> = heads.iter().map(label).collect();
    assert_eq!(labels, ["progress", "title", "due"]);
    let progress = &heads[0].geometry;
    assert_eq!(progress.width(), 200, "the widened column keeps its pixels");
    let (title, due) = (&heads[1].geometry, &heads[2].geometry);
    assert_eq!(
        title.x(),
        progress.x() + 200,
        "the heads follow one another"
    );
    assert_eq!(due.x(), title.x() + i32::try_from(title.width()).unwrap());
    let inside = |head: &fs_core_engine::Node, offset: i32| fs_core_engine::Point {
        x: head.geometry.x() + offset,
        y: head.geometry.y() + 1,
    };
    // 150 px from the left edge of the table is still the widened column, whatever an equal share would say
    assert_eq!(composed.head_at(inside(&heads[0], 150)), Some(heads[0].id));
    assert_eq!(composed.head_at(inside(&heads[1], 5)), Some(heads[1].id));
    assert_eq!(composed.head_at(inside(&heads[2], 5)), Some(heads[2].id));
    let total: u32 = heads.iter().map(|head| head.geometry.width()).sum();
    assert_eq!(total, 400, "the heads fill the width of the table");
}
