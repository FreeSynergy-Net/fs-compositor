//! Row of the isolation rules (see the crate docs): the trait `Engine` and the refusal codes carry no word that reads or injects
//! input, takes focus, touches the clipboard, drags, captures, grabs or reads back the scene. The six words and the polled events
//! are all there is; a new word of that kind fails here and needs a new decision first.
//!
//! Pattern: Example-based name scan; mutant: the name `inject_key` (and the other forbidden words) -> the scan reports it.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_code::ErrorCode;
use fs_engine_compositor_contract::EngineCode;

/// The words no name of the contract may contain.
const FORBIDDEN_WORDS: [&str; 11] = [
    "input",
    "inject",
    "key",
    "focus",
    "clipboard",
    "drop",
    "capture",
    "screenshot",
    "read_back",
    "scene",
    "grab",
];

/// The names (in snake case) that contain a forbidden word.
fn forbidden_names(names: &[String]) -> Vec<String> {
    names
        .iter()
        .filter(|name| {
            let snake = name.replace('-', "_");
            FORBIDDEN_WORDS.iter().any(|word| snake.contains(word))
        })
        .cloned()
        .collect()
}

/// The method names of the trait `Engine`, read from its source.
fn engine_method_names() -> Vec<String> {
    let source =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/engine.rs")).unwrap();
    source
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("fn "))
        .filter_map(|rest| rest.split(['(', '<']).next())
        .map(str::to_owned)
        .collect()
}

#[test]
fn the_engine_has_its_seven_methods_and_no_isolation_breaking_word() {
    let names = engine_method_names();
    assert_eq!(
        names,
        [
            "open",
            "open_target",
            "render",
            "raise",
            "close",
            "status",
            "events"
        ]
    );
    assert_eq!(forbidden_names(&names), Vec::<String>::new());
}

#[test]
fn no_refusal_code_carries_a_forbidden_word() {
    let mut names: Vec<String> = EngineCode::ALL
        .iter()
        .map(|code| code.as_str().to_owned())
        .collect();
    names.extend(
        EngineCode::ALL
            .iter()
            .map(|code| format!("{code:?}").to_lowercase()),
    );
    assert_eq!(forbidden_names(&names), Vec::<String>::new());
}

#[test]
fn the_scan_catches_a_forbidden_name() {
    let mutants: Vec<String> = [
        "inject_key",
        "read_input",
        "set_focus",
        "clipboard_get",
        "on_drop",
        "capture_screen",
        "screenshot",
        "read_back_scene",
        "grab_pointer",
        "scene-graph",
    ]
    .iter()
    .map(|name| (*name).to_owned())
    .collect();
    assert_eq!(forbidden_names(&mutants), mutants);
    assert_eq!(
        forbidden_names(&["open".to_owned(), "window-unknown".to_owned()]),
        [] as [std::string::String; 0]
    );
}
