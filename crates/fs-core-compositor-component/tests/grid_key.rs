//! The key of the layout of one grid is defined once: the same program, frontend and grid give the same key on every side.
//!
//! Pattern: Example-based rows over `GridKey` and `program_word`.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_component::grid_layout::{GridKey, KeyProblem, program_word};

#[test]
fn a_program_word_comes_from_the_last_word_of_the_kind() {
    assert_eq!(
        program_word("net.freesynergy.Tasks").as_deref(),
        Some("tasks")
    );
    assert_eq!(
        program_word("net.freesynergy.ScreenShots").as_deref(),
        Some("screen-shots")
    );
    assert_eq!(program_word("Calendar").as_deref(), Some("calendar"));
    assert_eq!(
        program_word("net.freesynergy.Plan2Do").as_deref(),
        Some("plan2-do")
    );
}

#[test]
fn a_kind_that_gives_no_kebab_word_gives_none() {
    for kind in [
        "",
        "net.freesynergy.",
        "net.freesynergy.Task_List",
        "a b",
        "net..-x",
    ] {
        assert_eq!(program_word(kind), None, "the kind {kind:?}");
    }
}

#[test]
fn one_real_program_gives_the_same_key_on_every_side() {
    // the compositor side: the program word of the kind its description extends; the settings side: the program of the record
    let program = program_word("net.freesynergy.Calendar").unwrap();
    let from_parts = GridKey::new(&program, "month", "events").unwrap();
    let from_record = GridKey::parse("calendar/month/events").unwrap();
    assert_eq!(from_parts, from_record);
    assert_eq!(from_parts.as_str(), "calendar/month/events");
}

#[test]
fn a_key_with_a_bad_part_or_shape_is_refused() {
    assert_eq!(GridKey::new("Tasks", "a", "b"), Err(KeyProblem::BadPart));
    assert_eq!(GridKey::new("a", "-b", "c"), Err(KeyProblem::BadPart));
    assert_eq!(GridKey::new("a", "b--c", "c"), Err(KeyProblem::BadPart));
    assert_eq!(GridKey::new("a", "b", ""), Err(KeyProblem::BadPart));
    assert_eq!(
        GridKey::new(&"a".repeat(65), "b", "c"),
        Err(KeyProblem::BadPart)
    );
    assert_eq!(GridKey::parse("a/b"), Err(KeyProblem::BadShape));
    assert_eq!(GridKey::parse("a/b/c/d"), Err(KeyProblem::BadShape));
    assert_eq!(GridKey::parse(""), Err(KeyProblem::BadShape));
    assert_eq!(GridKey::parse("a/B/c"), Err(KeyProblem::BadPart));
}
