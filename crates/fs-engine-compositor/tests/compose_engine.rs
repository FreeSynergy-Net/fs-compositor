//! Rows of the engine side of compose: a failing engine, a connection that is not the compositor's, and `render` through compose and
//! draw to a surface that is forgotten again.
//!
//! Pattern: Example-based rows over fakes of the ports.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;
mod windows_support;

use compose_support::{RECORDS, TASKS, read, task_form};
use fs_core_engine_contract::{ConnectionAudience, EngineFailure};
use fs_core_engine_kit::{FAKE_FRAME_BYTES, FakeEngineDraw};
use fs_engine_compositor::windows::CompositorLimits;
use fs_engine_compositor_contract::{Engine, EngineCode, LookRef, Size, SizeCeiling, Target};
use fs_engine_compositor_kit::FakeNonceSource;
use fs_engine_compositor_sources::{Admitted, FormData, ModuleName, Need};
use windows_support::{
    code, fakes_described, fakes_full, frontend, person, reference, request, target_of,
};

fn tasks_frontend() -> fs_engine_compositor_contract::FrontendRef {
    frontend()
}

fn setup() -> windows_support::Fakes {
    let fake = fakes_described(
        CompositorLimits::standard(),
        vec![(tasks_frontend(), read(TASKS))],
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

#[test]
fn a_failing_engine_refuses_with_compose_failed_and_forgets_the_new_surface() {
    let fake = fakes_full(
        CompositorLimits::standard(),
        vec![(tasks_frontend(), read(TASKS))],
        FakeEngineDraw::new().failing_with(EngineFailure::DeviceLost),
        ConnectionAudience::Compositor,
        FakeNonceSource::new(),
    );
    let anna = person(1);
    let a = fake.compositor.as_subject(anna.clone());
    let refusal = a.open(request(&anna)).unwrap_err();
    assert_eq!(refusal.code(), EngineCode::ComposeFailed);
    let log = fake.draw.log();
    assert_eq!(
        log.forgotten.len(),
        1,
        "the surface made for the failed window is forgotten"
    );
    assert_eq!(
        a.status().windows,
        [] as [fs_engine_compositor_contract::WindowStatus; 0]
    );
}

#[test]
fn a_connection_that_is_not_the_compositors_gets_no_trusted_layer_through() {
    let fake = fakes_full(
        CompositorLimits::standard(),
        vec![(tasks_frontend(), read(TASKS))],
        FakeEngineDraw::new(),
        ConnectionAudience::Other,
        FakeNonceSource::new(),
    );
    let anna = person(1);
    let a = fake.compositor.as_subject(anna.clone());
    let refusal = a.open(request(&anna)).unwrap_err();
    assert_eq!(refusal.code(), EngineCode::ComposeFailed);
    assert_eq!(
        fake.engine.drawn(),
        [] as [fs_core_engine_contract::Scene; 0]
    );
}

#[test]
fn render_composes_and_draws_to_a_surface_that_is_forgotten_again() {
    let fake = setup();
    let a = fake.compositor.as_subject(person(1));
    let wide = SizeCeiling::new(4096).unwrap();
    let picture = a
        .render(
            target_of(tasks_frontend()),
            Size::new(300, 200, wide).unwrap(),
            LookRef(reference("urn:fs:look:default")),
        )
        .unwrap();
    assert_eq!(picture.bytes, FAKE_FRAME_BYTES);
    let log = fake.draw.log();
    assert_eq!((log.drawn.len(), log.forgotten.len()), (1, 1));
    assert_eq!(log.drawn[0], log.forgotten[0]);
    assert_eq!(
        code(a.render(
            Target::of_kind(reference("urn:fs:kind:task")),
            Size::new(300, 200, wide).unwrap(),
            LookRef(reference("urn:fs:look:default"))
        )),
        EngineCode::TargetUnknown
    );
}
