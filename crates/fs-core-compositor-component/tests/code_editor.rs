//! Tests of the block `code-editor`: its values match the contract entry, marks and the cursor are moved into the text, the text and the
//! words have bounds.

use fs_core_compositor_component::{BlockName, Catalog};

fn name(text: &str) -> BlockName {
    BlockName::parse(text).expect("a block name")
}

#[test]
fn the_code_editor_values_match_their_block() {
    use fs_core_compositor_component::code_editor::{BLOCK, CodeEditor, Mark, Position, Severity};
    let catalog = Catalog::first_light();
    let block = catalog.get(&name(BLOCK)).expect("code-editor");
    for part in ["root", "gutter", "line-number", "code", "mark", "hint"] {
        assert!(block.has_part(part), "{part}");
    }
    let editor = CodeEditor {
        text: "a\nbc\nd".into(),
        cursor: Position { line: 2, column: 1 },
        selection_from: Some(Position { line: 0, column: 0 }),
        marks: vec![
            Mark {
                line: 9,
                start: 0,
                end: 1,
                severity: Severity::Error,
                words: "gone".into(),
            },
            Mark {
                line: 1,
                start: 1,
                end: 2,
                severity: Severity::Error,
                words: "bad".into(),
            },
        ],
        focused: true,
        ..CodeEditor::default()
    };
    assert_eq!(editor.states(), ["invalid", "focus"]);
    assert_eq!(editor.shown_marks().len(), 1);
    assert_eq!(editor.hidden_marks(), 1);
    assert_eq!(editor.selected_text().as_deref(), Some("a\nbc\nd"));
    let off = CodeEditor {
        cursor: Position {
            line: 40,
            column: 40,
        },
        ..editor
    };
    assert_eq!(off.cursor_in_text(), Position { line: 2, column: 1 });
}

#[test]
fn a_mark_is_moved_into_its_line_and_its_words_are_cut() {
    use fs_core_compositor_component::code_editor::{CodeEditor, MOST_WORDS_CHARS, Mark, Severity};
    let mark = |line, start, end, words: &str| Mark {
        line,
        start,
        end,
        severity: Severity::Warning,
        words: words.into(),
    };
    let editor = CodeEditor {
        text: "abc\nde".into(),
        marks: vec![
            mark(0, 2, 99, "past the end"),
            mark(0, 9, 12, "start past the end"),
            mark(1, 2, 0, "reversed"),
            mark(0, 0, 1, &"w".repeat(MOST_WORDS_CHARS + 50)),
        ],
        ..CodeEditor::default()
    };
    let shown = editor.shown_marks();
    let spans: Vec<(usize, usize, usize)> =
        shown.iter().map(|m| (m.line, m.start, m.end)).collect();
    assert_eq!(spans, [(0, 0, 1), (0, 2, 3), (0, 3, 3), (1, 2, 2)]);
    assert!(shown.iter().all(|m| m.start <= m.end));
    assert_eq!(shown[0].words.chars().count(), MOST_WORDS_CHARS);
}

#[test]
fn a_carriage_return_before_a_line_feed_is_not_part_of_the_line() {
    use fs_core_compositor_component::code_editor::{CodeEditor, Position};
    let editor = CodeEditor {
        text: "ab\r\ncd".into(),
        cursor: Position { line: 0, column: 9 },
        ..CodeEditor::default()
    };
    assert_eq!(editor.lines(), ["ab", "cd"]);
    assert_eq!(editor.line_count(), 2);
    assert_eq!(editor.cursor_in_text(), Position { line: 0, column: 2 });
}

#[test]
fn a_text_past_the_bound_is_cut_at_a_character_and_says_how_much() {
    use fs_core_compositor_component::code_editor::{CodeEditor, MOST_TEXT_BYTES};
    let editor = CodeEditor {
        text: format!("{}é", "a".repeat(MOST_TEXT_BYTES - 1)),
        ..CodeEditor::default()
    };
    assert_eq!(editor.shown_text().len(), MOST_TEXT_BYTES - 1);
    assert_eq!(editor.hidden_text_bytes(), 2);
}

#[test]
fn a_selection_past_the_last_line_is_moved_into_the_text() {
    use fs_core_compositor_component::code_editor::{CodeEditor, Position};
    let editor = CodeEditor {
        text: "ab\ncd".into(),
        selection_from: Some(Position {
            line: 50,
            column: 50,
        }),
        ..CodeEditor::default()
    };
    assert_eq!(
        editor.selection_in_text(),
        Some(Position { line: 1, column: 2 })
    );
}
