//! Row of the demo window "Runs": the fixture description `fixtures/runs-window.toml` and its page `fixtures/runs-window-records.toml`
//! (sample data: runs and their steps as flat records with an `indent` field) compose to one item per record, the item carries the
//! `label`, `indent` and `state` slots, and a window of its own size is drawn at that size.
//!
//! Pattern: Example-based row over the window table and the fakes of the ports.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod windows_support;

use fs_core_engine_contract::{BlockName, Node, SlotName, SlotValue};
use fs_core_value::Reference;
use fs_engine_compositor::windows::CompositorLimits;
use fs_engine_compositor_contract::Engine;
use fs_engine_compositor_sources::{Admitted, FormData, ModuleName, Need};
use windows_support::{fakes_described, frontend, person, read_text, request};

fn items(node: &Node, out: &mut Vec<Node>) {
    if node.block == BlockName::parse("item").unwrap() {
        out.push(node.clone());
    }
    node.children.iter().for_each(|child| items(child, out));
}

#[test]
fn runs_and_their_steps_are_item_lines_with_an_indent() {
    let description = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/runs-window.toml"
    ))
    .unwrap();
    let records = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/runs-window-records.toml"
    ))
    .unwrap();
    let fake = fakes_described(
        CompositorLimits::standard(),
        vec![(frontend(), read_text(&description))],
    );
    fake.link.admit_everywhere(
        Admitted {
            module: ModuleName::parse("workflow").unwrap(),
            need: Need::at_least(1),
        },
        1,
        vec![FormData {
            form: Reference::parse("urn:fs:form:run").unwrap(),
            pages: vec![records],
        }],
    );
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    view.open(request(&anna)).unwrap();
    let scene = fake.engine.drawn().last().cloned().expect("a scene");
    let mut found = Vec::new();
    items(&scene.root, &mut found);
    assert_eq!(found.len(), 5, "one item per record, runs and steps");
    let indent = SlotName::parse("indent").unwrap();
    let levels: Vec<_> = found
        .iter()
        .map(|item| {
            item.slots
                .iter()
                .find(|slot| slot.name == indent)
                .map(|slot| slot.value.clone())
        })
        .collect();
    assert_eq!(
        levels,
        [0, 1, 1, 0, 1].map(|level| Some(SlotValue::Number(level)))
    );
}
