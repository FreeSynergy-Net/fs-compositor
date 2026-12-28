//! Rows of the held key: a repeat of a key (`repeat: true`) never fires a window shortcut, so a destroying line (one that asks to confirm)
//! acts on the first press only.
//!
//! Pattern: Example-based rows over the window table and the fakes of the ports.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;
mod windows_support;

use compose_support::{RECORDS, TASKS, task_form};
use fs_core_engine_contract::{Gesture, KeyName, RawInput};
use fs_engine_compositor::windows::{CompositorLimits, InputOutcome};
use fs_engine_compositor_contract::Engine;
use fs_engine_compositor_sources::{Admitted, FormData, ModuleName, Need};
use windows_support::{Fakes, fakes_described, frontend, person, read_text, request};

fn setup() -> Fakes {
    let mut text = TASKS.to_owned();
    text.push_str(
        r#"
[[menu]]
elem = "menu:1"
kind = "command"
label = "tasks-heading"
source = 1
command = "tasks.delete"
confirm = "confirm"
key = "Ctrl+W"
"#,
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
    fake
}

fn key(repeat: bool) -> RawInput {
    RawInput {
        position: None,
        gesture: Gesture::Key {
            key: KeyName::parse("ctrl-w").unwrap(),
            repeat,
        },
    }
}

#[test]
fn a_repeat_of_a_key_never_fires_a_line_that_asks_to_confirm() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let window = view.open(request(&anna)).unwrap();
    assert_eq!(
        view.input(window, key(true)).unwrap(),
        InputOutcome::Ignored
    );
    assert_eq!(
        fake.sink.handed().len(),
        0,
        "a repeat alone hands off nothing"
    );
    assert!(matches!(
        view.input(window, key(false)).unwrap(),
        InputOutcome::HandedOff(_)
    ));
    assert_eq!(
        view.input(window, key(true)).unwrap(),
        InputOutcome::Ignored
    );
    assert_eq!(
        fake.sink.handed().len(),
        1,
        "the held key fires nothing again"
    );
}
