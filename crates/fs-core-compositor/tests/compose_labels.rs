//! Rows of the label of a menu line: the message of the description, else the shared text, else the KEY itself (never blank).
//!
//! Pattern: Example-based rows over `compose`.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;

use compose_support::{Case, TASKS, read};
use fs_core_compositor::compose::{ComposeSettings, SharedTexts, compose};
use fs_core_compositor::description::Name;
use fs_core_engine_contract::{Node, SlotName, SlotValue};

fn labels(node: &Node, out: &mut Vec<String>) {
    let wanted = SlotName::parse("label").unwrap();
    for slot in node.slots.iter().filter(|s| s.name == wanted) {
        if let SlotValue::Text(text) = &slot.value {
            out.push(text.as_str().to_owned());
        }
    }
    node.children.iter().for_each(|child| labels(child, out));
}

fn labels_with(settings: ComposeSettings) -> Vec<String> {
    let mut case = Case::tasks();
    case.description = read(&format!(
        "{TASKS}\n[[menu]]\nelem = \"menu:0\"\nkind = \"standard-program\"\n"
    ));
    case.settings = settings;
    let composed = compose(&case.input()).expect("composes");
    let mut out = Vec::new();
    labels(&composed.scene().root, &mut out);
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
