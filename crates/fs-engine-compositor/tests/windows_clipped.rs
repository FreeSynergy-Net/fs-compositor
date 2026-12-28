//! Rows of a clipped menu entry: the shortcut table is built from the menu lines of the description, not from the drawn bar, so the
//! shortcut of a top-level entry that has no room in the bar (not drawn) stays active.
//!
//! Pattern: Example-based rows over the window table and the fakes of the ports.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;
mod windows_support;

use std::fmt::Write;

use compose_support::{RECORDS, TASKS, task_form};
use fs_core_engine_contract::{Gesture, KeyName, RawInput};
use fs_engine_compositor::windows::{CompositorLimits, InputOutcome};
use fs_engine_compositor_contract::Engine;
use fs_engine_compositor_sources::{Admitted, FormData, ModuleName, Need};
use windows_support::{fakes_described, frontend, person, read_text, request};

#[test]
fn the_shortcut_of_a_clipped_entry_still_hands_off_its_command() {
    // 400 top-level entries do not fit in the bar; the last one is a command line with a shortcut
    let mut text = TASKS.to_owned();
    for n in 0..399 {
        write!(
            text,
            "\n[[menu]]\nelem = \"menu:m{n}\"\nkind = \"menu\"\nlabel = \"tasks-heading\"\n"
        )
        .unwrap();
    }
    text.push_str(
        "\n[[menu]]\nelem = \"menu:last\"\nkind = \"command\"\nlabel = \"tasks-heading\"\nsource = 1\ncommand = \"tasks.open\"\nkey = \"Ctrl+W\"\n",
    );
    let fake = fakes_described(
        CompositorLimits::standard(),
        vec![(frontend(), read_text(&text))],
    );
    fake.link.admit_everywhere(
        Admitted {
            module: ModuleName::parse("tasks").unwrap(),
            need: Need::at_least(1),
        },
        1,
        vec![FormData {
            form: task_form(),
            pages: vec![RECORDS.as_bytes().to_vec()],
        }],
    );
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    let key = RawInput {
        position: None,
        gesture: Gesture::Key {
            key: KeyName::parse("ctrl-w").unwrap(),
            repeat: false,
        },
    };
    match view.input(window, key).unwrap() {
        InputOutcome::HandedOff(request) => assert_eq!(request.word().as_str(), "tasks.open"),
        other => panic!("the clipped entry's shortcut must act, got {other:?}"),
    }
}
