//! Rows of the contract: the types alone (the engine's own checks, such as the actor against the stamp, are tested in the engine).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_code::{ErrorCode, message_key};
use fs_core_value::{PartyKind, PersonRef, Reference};
use fs_engine_compositor_contract::{
    ActorRef, EngineCode, EngineReadiness, EngineRefusal, EventCursor, FrontendRef, OpenWindow,
    PictureFormat, RENDER_SIZE_CODE_CEILING, Size, SizeCeiling, StartView, WindowData, WindowExit,
};

fn reference(text: &str) -> Reference {
    Reference::parse(text).expect("a valid reference")
}

fn actor() -> ActorRef {
    ActorRef(PersonRef {
        id: reference("urn:uuid:0190a000-0000-7000-8000-000000000001"),
        kind: PartyKind::Person,
        frozen_copy: None,
    })
}

fn frontend() -> FrontendRef {
    FrontendRef(reference("urn:fs:frontend:calendar:1"))
}

#[test]
fn an_open_request_always_carries_its_actor() {
    let request = OpenWindow::new(frontend(), actor());
    assert_eq!(request.actor(), &actor());
    assert_eq!(request.data(), WindowData::Real);
    assert!(request.placement().is_none() && request.restore().is_none());
    let sample = OpenWindow::new(frontend(), actor()).with_data(WindowData::Sample);
    assert_eq!(sample.data(), WindowData::Sample);
}

#[test]
fn the_picture_format_defaults_to_jpeg_xl() {
    assert_eq!(PictureFormat::default(), PictureFormat::JpegXl);
}

#[test]
fn a_size_is_checked_against_the_ceiling() {
    let ceiling = SizeCeiling::new(2000).unwrap();
    assert!(Size::new(2000, 1, ceiling).is_ok());
    assert_eq!(
        Size::new(2001, 10, ceiling).unwrap_err().code(),
        EngineCode::SizeTooLarge
    );
    assert_eq!(
        Size::new(0, 10, ceiling).unwrap_err().code(),
        EngineCode::SizeEmpty
    );
}

#[test]
fn the_ceiling_of_data_stays_under_the_ceiling_of_the_code() {
    assert!(SizeCeiling::new(RENDER_SIZE_CODE_CEILING).is_ok());
    for bad in [0, RENDER_SIZE_CODE_CEILING + 1, u32::MAX] {
        assert_eq!(
            SizeCeiling::new(bad).unwrap_err().code(),
            EngineCode::SizeCeilingBad
        );
    }
}

#[test]
fn an_old_cursor_has_a_code_and_cursors_order() {
    let gap: EngineRefusal = fs_engine_compositor_contract::refuse(EngineCode::EventGap);
    assert_eq!(
        message_key(gap.code()),
        "core-compositor-contract-error-event-gap"
    );
    assert!(EventCursor::first() < EventCursor::first().after(1));
    assert_eq!(EventCursor::at(5).after(2).number(), 7);
}

#[test]
fn every_code_has_a_distinct_kebab_name() {
    let mut names: Vec<&str> = EngineCode::ALL.iter().map(|c| c.as_str()).collect();
    names.sort_unstable();
    let before = names.len();
    names.dedup();
    assert_eq!(before, names.len());
    assert!(
        names
            .iter()
            .all(|n| { n.chars().all(|c| c.is_ascii_lowercase() || c == '-') })
    );
}

#[test]
fn too_many_windows_has_its_code_and_message_key() {
    assert_eq!(EngineCode::TooManyWindows.as_str(), "too-many-windows");
    assert_eq!(
        message_key(EngineCode::TooManyWindows),
        "core-compositor-contract-error-too-many-windows"
    );
    assert!(EngineCode::ALL.contains(&EngineCode::TooManyWindows));
    assert_eq!(EngineCode::ComposeFailed.as_str(), "compose-failed");
}

#[test]
fn the_contract_has_no_word_to_act_or_to_undo() {
    let source =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/engine.rs")).unwrap();
    let methods: Vec<&str> = source
        .lines()
        .filter_map(|l| l.trim().strip_prefix("fn "))
        .filter_map(|l| l.split(['(', '<']).next())
        .collect();
    assert_eq!(
        methods,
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
}

#[test]
fn another_subjects_window_and_a_missing_one_answer_the_same_code() {
    // The engine answers `window-unknown` for both; the contract has one code for it and a distinct one for a plain starter stamp.
    assert_eq!(EngineCode::WindowUnknown.as_str(), "window-unknown");
    assert_eq!(
        EngineCode::DelegationRequired.as_str(),
        "delegation-required"
    );
    assert_ne!(EngineCode::WindowUnknown, EngineCode::ActorMismatch);
}

#[test]
fn data_and_readiness_are_words_not_flags() {
    assert_eq!(WindowData::default(), WindowData::Real);
    assert_ne!(EngineReadiness::Starting, EngineReadiness::Ready);
    assert_ne!(EngineReadiness::Ready, EngineReadiness::Stopping);
}

#[test]
fn a_start_view_is_optional_and_only_names_what_to_show() {
    assert!(OpenWindow::new(frontend(), actor()).start_view().is_none());
    let view = StartView {
        form: reference("urn:fs:form:me:1"),
        record: None,
    };
    let request = OpenWindow::new(frontend(), actor()).with_start_view(view.clone());
    assert_eq!(request.start_view(), Some(&view));
}

#[test]
fn a_window_exit_is_a_word_and_has_no_default() {
    // That it has no `Default` is the `compile_fail` doc test of `WindowExit`.
    let all = [
        WindowExit::Ok,
        WindowExit::Failed,
        WindowExit::Usage,
        WindowExit::Contract,
    ];
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            assert_ne!(a, b);
        }
    }
}
