//! Row CS1: a status line is a block `status-line` whose slots are bound to views: the text view fills `text`, the problem view sets the
//! flag `problem` while it shows a text. Nothing in the compositor knows what the views are.
//!
//! Pattern: Example-based rows over the pure function `compose`.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;

use compose_support::Case;
use fs_compositor::compose::{ComposeSettings, LiveTexts, compose};
use fs_compositor::description::Name;
use fs_core_engine_contract::{BlockName, SlotName, SlotValue};

const STATUS: &str = r#"
schema = 4
kind = "frontend"
id = "status-window"
extends = "net.freesynergy.Tasks"
title = "status-title"

[[page]]
elem = "page:main"
page = "main"
frame = "app-window"
navigation = "single"

[[page.place]]
elem = "block:main/status"
at = "status"
block = "status-line"

[[page.place.bind]]
elem = "bind:status/1"
slot = "text"
nth = 0
view = "status-text"

[[page.place.bind]]
elem = "bind:status/2"
slot = "problem"
nth = 0
view = "status-problem"

[[message]]
elem = "message:title"
key = "status-title"
lang = "en"
text = "Status"
"#;

fn case(views: LiveTexts) -> Case {
    let mut case = Case::tasks();
    case.description = {
        let known =
            fs_compositor::description::KnownBlocks::from_names(["status-line", "app-window"])
                .unwrap();
        fs_compositor::description::read_description(
            STATUS,
            &known,
            fs_compositor::description::ReadLimits::default(),
        )
        .unwrap()
    };
    case.supported = fs_compositor::compose::BlockSupport::from_capabilities(
        &fs_core_engine_contract::EngineCapabilities {
            blocks: ["app-window", "status-line"]
                .iter()
                .map(|b| BlockName::parse(b).unwrap())
                .collect(),
            max_size: fs_core_engine_contract::MaxSize {
                width: 4096,
                height: 4096,
            },
            formats: vec![fs_core_engine_contract::FrameFormat::Png],
            looks: Vec::new(),
            profile: fs_core_engine_contract::EngineProfile::default(),
        },
    );
    case.forms = Vec::new();
    case.views = views;
    case
}

fn status_slots(case: &Case) -> (Option<SlotValue>, Option<SlotValue>) {
    let composed = compose(&case.input()).unwrap();
    let node = &composed.scene().root.children[0];
    assert_eq!(node.block, BlockName::parse("status-line").unwrap());
    let find = |name: &str| {
        let wanted = SlotName::parse(name).unwrap();
        node.slots
            .iter()
            .find(|s| s.name == wanted)
            .map(|s| s.value.clone())
    };
    (find("text"), find("problem"))
}

fn name(word: &str) -> Name {
    Name::parse(word).unwrap()
}

#[test]
fn cs1_the_status_text_shows_and_the_problem_flag_follows_the_problem_view() {
    let info = LiveTexts::none().with(name("status-text"), "3 tasks".to_owned());
    let (text, problem) = status_slots(&case(info));
    assert_eq!(
        text,
        Some(SlotValue::Text(
            fs_core_engine_contract::DisplayText::new("3 tasks").unwrap()
        ))
    );
    assert_eq!(problem, Some(SlotValue::Flag(false)));

    let trouble = LiveTexts::none()
        .with(name("status-text"), "Sync failed".to_owned())
        .with(name("status-problem"), "Sync failed".to_owned());
    let (text, problem) = status_slots(&case(trouble));
    assert!(matches!(text, Some(SlotValue::Text(_))));
    assert_eq!(problem, Some(SlotValue::Flag(true)));
}

#[test]
fn cs1_a_status_view_that_shows_nothing_leaves_the_text_empty_and_the_flag_false() {
    let (text, problem) = status_slots(&case(LiveTexts::none()));
    assert_eq!(text, None);
    assert_eq!(problem, Some(SlotValue::Flag(false)));
}

#[test]
fn cs1_the_flag_slots_are_a_setting() {
    let mut case = case(LiveTexts::none().with(name("status-text"), "x".to_owned()));
    case.settings = ComposeSettings::standard().with_flag_slots(Vec::new());
    let (_, problem) = status_slots(&case);
    assert_eq!(
        problem, None,
        "no flag slot: an empty view leaves the slot empty"
    );
}

#[test]
fn m4_an_engine_without_a_status_line_gets_a_text_block() {
    let mut case = case(LiveTexts::none().with(name("status-text"), "3 tasks".to_owned()));
    case.supported = fs_compositor::compose::BlockSupport::from_capabilities(
        &fs_core_engine_contract::EngineCapabilities {
            blocks: ["app-window", "text"]
                .iter()
                .map(|b| BlockName::parse(b).unwrap())
                .collect(),
            max_size: fs_core_engine_contract::MaxSize {
                width: 4096,
                height: 4096,
            },
            formats: vec![fs_core_engine_contract::FrameFormat::Png],
            looks: Vec::new(),
            profile: fs_core_engine_contract::EngineProfile::default(),
        },
    );
    let composed = compose(&case.input()).unwrap();
    assert_eq!(
        composed.scene().root.children[0].block,
        BlockName::parse("text").unwrap()
    );
}
