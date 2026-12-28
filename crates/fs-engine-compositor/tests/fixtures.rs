//! The real descriptions copied into `tests/fixtures/` (sources in `SOURCES.md`) read cleanly, and the one with the undefined trigger
//! word `save` is refused. Pattern: Golden-file test over real data.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use common::{fixture, fixture_without_exec as fixture_schema4, read};
use fs_engine_compositor::description::{
    DescriptionCode, MenuKind, Navigation, PageFrame, PlaceContent, SampleValue, Trigger,
};

#[test]
fn the_workbench_description_reads_cleanly() {
    let description = read(&fixture_schema4("workbench-captures.toml")).unwrap();
    assert_eq!(description.id.as_str(), "capture-tiles");
    assert_eq!(description.pages[0].frame, PageFrame::Workbench);
    assert_eq!(description.pages[0].navigation, Navigation::Single);
    assert_eq!(description.sources.len(), 1);
    assert_eq!(description.menu[1].children.len(), 2);
    assert_eq!(description.menu[0].kind, MenuKind::StandardProgram);
    assert_eq!(
        description.menu[1].children[0].command.as_ref().unwrap().0,
        1
    );
    let PlaceContent::Block(block) = &description.pages[0].places[0].content else {
        panic!("a block")
    };
    assert_eq!(block.block.as_str(), "tile-grid");
    assert_eq!(block.source, Some(1));
    assert!(description.actions[0].confirm);
}

#[test]
fn the_description_with_several_triggers_reads_cleanly() {
    let description = read(&fixture_schema4("actions-drawing.toml")).unwrap();
    let triggers: Vec<Trigger> = description.actions.iter().map(|a| a.trigger).collect();
    assert_eq!(
        triggers,
        [
            Trigger::Activate,
            Trigger::MoveItem,
            Trigger::Resize,
            Trigger::Create
        ]
    );
    assert_eq!(description.pages[0].navigation, Navigation::ListDetail);
    assert_eq!(description.sources[1].scope.as_str(), "single-record");
    assert_eq!(description.messages.len(), 16);
}

#[test]
fn the_description_with_a_sample_section_keeps_it_opaque() {
    let description = read(&fixture_schema4("sample-gallery.toml")).unwrap();
    let sample = description.sample.expect("a sample section");
    assert_eq!(sample.entries()["seed"], SampleValue::Integer(45));
    let SampleValue::Table(anchor) = &sample.entries()["anchor"] else {
        panic!("a table")
    };
    assert_eq!(
        anchor["zone"],
        SampleValue::Text("Europe/Berlin".to_owned())
    );
}

#[test]
fn the_real_description_with_the_word_save_is_refused() {
    assert_eq!(
        read(&fixture_schema4("refused-save-document.toml")).unwrap_err(),
        DescriptionCode::TriggerUnknown
    );
}

#[test]
fn the_byte_copies_with_exec_are_refused_in_schema_4() {
    for name in [
        "workbench-captures.toml",
        "actions-drawing.toml",
        "sample-gallery.toml",
    ] {
        assert_eq!(
            read(&fixture(name)).unwrap_err(),
            DescriptionCode::ExecNotInSchema4,
            "{name}"
        );
    }
}

#[test]
fn the_derived_schema_4_fixture_without_exec_reads_cleanly() {
    let description = read(&fixture("derived-capture-no-exec.toml")).unwrap();
    assert!(description.exec.is_none());
}
