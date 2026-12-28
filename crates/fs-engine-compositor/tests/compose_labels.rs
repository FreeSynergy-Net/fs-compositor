//! Rows of the label of a menu line: the message of the description, else the shared text, else the KEY itself (never blank).
//!
//! Pattern: Example-based rows over `compose`.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;

use compose_support::{Case, TASKS, read};
use fs_core_engine_contract::{Node, SlotName, SlotValue};
use fs_core_format_shortcut::Platform;
use fs_engine_compositor::compose::{ComposeSettings, MenuState, SharedTexts, compose};
use fs_engine_compositor::description::{ElementId, Name};

fn texts_of(node: &Node, slot: &str, out: &mut Vec<String>) {
    let wanted = SlotName::parse(slot).unwrap();
    for found in node.slots.iter().filter(|s| s.name == wanted) {
        if let SlotValue::Text(text) = &found.value {
            out.push(text.as_str().to_owned());
        }
    }
    node.children
        .iter()
        .for_each(|child| texts_of(child, slot, out));
}

fn labels_with(settings: ComposeSettings) -> Vec<String> {
    let mut case = Case::tasks();
    case.description = read(&format!(
        "{TASKS}\n[[menu]]\nelem = \"menu:0\"\nkind = \"standard-program\"\n"
    ));
    case.settings = settings;
    let composed = compose(&case.input()).expect("composes");
    let mut out = Vec::new();
    texts_of(&composed.scene().root, "label", &mut out);
    out
}

#[test]
fn a_label_with_no_message_and_no_shared_text_shows_its_key() {
    assert!(
        labels_with(ComposeSettings::standard()).contains(&"shell-menu-program".to_owned()),
        "the key is the label while no text is known"
    );
}

#[test]
fn a_shared_text_wins_over_the_key() {
    let pack = SharedTexts::new().with(
        Name::parse("shell-menu-program").unwrap(),
        Name::parse("en").unwrap(),
        "Program",
    );
    let shown = labels_with(ComposeSettings::standard().with_shared_texts(pack));
    assert!(shown.contains(&"Program".to_owned()), "{shown:?}");
    assert!(!shown.contains(&"shell-menu-program".to_owned()));
}

/// The shortcut texts of the open standard program menu on `platform`.
fn standard_shortcuts(platform: Platform) -> Vec<String> {
    let mut case = Case::tasks();
    case.description = read(&format!(
        "{TASKS}\n[[menu]]\nelem = \"menu:0\"\nkind = \"standard-program\"\n"
    ));
    case.settings = ComposeSettings::standard().with_primary_modifier(platform);
    case.menu = MenuState {
        open: vec![ElementId::parse("menu:standard-program").unwrap()],
        ..MenuState::default()
    };
    let composed = compose(&case.input()).expect("the standard menu composes on every platform");
    let mut out = Vec::new();
    texts_of(&composed.scene().root, "shortcut", &mut out);
    out
}

#[test]
fn the_standard_quit_has_no_shortcut_on_apple_and_keeps_it_elsewhere() {
    assert_eq!(standard_shortcuts(Platform::Apple), Vec::<String>::new());
    for platform in [Platform::Linux, Platform::Windows] {
        assert_eq!(standard_shortcuts(platform), ["Primary+Q"]);
    }
}
