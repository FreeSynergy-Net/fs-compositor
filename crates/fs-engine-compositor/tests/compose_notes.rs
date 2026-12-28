//! Rows of the notes of a compose: a top-level menu entry with no room left in the bar is not drawn, the compose succeeds and its
//! result names every entry that was left out.
//!
//! Pattern: Example-based rows over `compose`.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;

use std::fmt::Write;

use compose_support::{Case, TASKS, read};
use fs_engine_compositor::compose::{NoteCode, compose};
use fs_engine_compositor::description::ElementId;

#[test]
fn entries_with_no_room_in_the_bar_are_noted_and_the_compose_succeeds() {
    let mut many = String::new();
    for n in 0..400 {
        write!(
            many,
            "[[menu]]\nelem = \"menu:m{n}\"\nkind = \"menu\"\nlabel = \"entry\"\n"
        )
        .unwrap();
    }
    let mut case = Case::tasks();
    case.description = read(&format!("{TASKS}\n{many}"));
    // the window is 400 wide and an entry 120: the entries m0, m1, m2 fit whole, m3 is cut, m4 and the rest have no room
    let composed = compose(&case.input()).expect("the compose succeeds");
    let notes = composed.notes();
    assert_eq!(notes.len(), 396);
    assert_eq!(notes[0].code(), NoteCode::MenuBarOverflow);
    assert_eq!(notes[0].code().as_str(), "menu-bar-overflow");
    assert_eq!(notes[0].element(), &ElementId::parse("menu:m4").unwrap());
}

#[test]
fn a_menu_that_fits_has_no_notes() {
    let mut case = Case::tasks();
    case.description = read(&format!(
        "{TASKS}\n[[menu]]\nelem = \"menu:m0\"\nkind = \"menu\"\nlabel = \"entry\"\n"
    ));
    let composed = compose(&case.input()).unwrap();
    assert_eq!(composed.notes().len(), 0);
}
