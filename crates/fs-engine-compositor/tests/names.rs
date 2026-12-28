//! The grammar edges of the typed names (ported from the old rows for the element id rule), the closed words and the block list.
//!
//! Pattern: Boundary-value table test.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_engine_compositor::description::{
    CommandName, DROPPED_TRIGGER_WORDS, ElementId, KnownBlocks, Name, ScopeToken, Trigger, Word,
};

#[test]
fn the_element_id_rule() {
    for ok in ["a", "block:x/y", &"a".repeat(128)] {
        assert!(ElementId::parse(ok).is_some(), "{ok}");
    }
    for bad in ["", "-a", "A", "a b", &"a".repeat(129), "\u{e4}"] {
        assert!(ElementId::parse(bad).is_none(), "{bad}");
    }
}

#[test]
fn plain_names_and_command_names() {
    for ok in ["a", "board-wip", "a1"] {
        assert!(Name::parse(ok).is_some(), "{ok}");
    }
    for bad in ["", "-a", "a-", "a--b", "A", "a.b", &"a".repeat(65)] {
        assert!(Name::parse(bad).is_none(), "{bad}");
    }
    assert!(CommandName::parse("drawing.shape.place.set").is_some());
    for bad in ["", ".a", "a.", "a..b", "a b"] {
        assert!(CommandName::parse(bad).is_none(), "{bad}");
    }
}

#[test]
fn the_scope_token_grammar() {
    for ok in [
        "all",
        "lanes:column:{selected-list}",
        "members?group={selected-list}&filter=former",
        "urn:uuid:0-1",
    ] {
        assert!(ScopeToken::parse(ok).is_some(), "{ok}");
    }
    for bad in ["", "a b", "a\"b", "a\\b", &"a".repeat(257)] {
        assert!(ScopeToken::parse(bad).is_none(), "{bad}");
    }
}

#[test]
fn the_ten_used_triggers_round_trip_and_the_dropped_words_are_not_triggers() {
    assert_eq!(Trigger::ALL.len(), 10);
    for trigger in Trigger::ALL {
        assert_eq!(Trigger::from_word(trigger.word()), Some(*trigger));
    }
    assert_eq!(
        Trigger::ALL.len() + DROPPED_TRIGGER_WORDS.len(),
        21,
        "the old crate defined 21"
    );
    for word in DROPPED_TRIGGER_WORDS {
        assert_eq!(Trigger::from_word(word), None, "{word}");
    }
    assert_eq!(Trigger::from_word("save"), None);
}

#[test]
fn a_bad_block_name_in_the_known_list_is_refused() {
    assert!(KnownBlocks::from_names(["grid", "empty-state"]).is_ok());
    assert!(KnownBlocks::from_names(["Grid"]).is_err());
}
