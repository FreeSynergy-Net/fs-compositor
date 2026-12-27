//! Rows of `redraw_all` and `Views::language` (row case3-second-window of C6, C12): two windows of one frontend follow one live language
//! in the same frame step, with no reopen; closing one leaves the other as it was and still following; a window that cannot be drawn is
//! reported while the others are drawn again; a views port that knows no language keeps the language of the compose settings.
//!
//! Pattern: Example-based rows over the window table and the fakes of the ports.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod windows_support;

use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use fs_core_compositor::compose::ComposeSettings;
use fs_core_compositor::windows::{
    Compositor, CompositorLimits, Connection, DescriptionSource, Parts, PortSet, Redrawn, Resolved,
};
use fs_core_compositor_contract::{Engine, EngineCode, EngineRefusal, FrontendRef, refuse};
use fs_core_compositor_kit::{
    FakeActionSink, FakeClock, FakeDescriptionSource, FakeDoor, FakeModuleLink, FakeNonceSource,
    FakeViews, RecordingDraw, SharedLink,
};
use fs_core_engine_contract::{BlockName, ConnectionAudience, Scene, SlotName, SlotValue};
use fs_core_engine_kit::FakeEngineDraw;
use windows_support::{
    DRAWN_BLOCKS, Fakes, TestDraw, fakes_described, frontend, other_frontend, person, read_text,
    request, target_of,
};

fn description(id: &str, de_title: &str) -> String {
    format!(
        r#"
schema = 4
kind = "frontend"
id = "{id}"
extends = "net.freesynergy.Tasks"
title = "window-title"

[[page]]
elem = "page:main"
page = "main"
frame = "app-window"
navigation = "single"

[[page.place]]
elem = "block:main/note"
at = "note"
block = "text"

[[message]]
elem = "message:en"
key = "window-title"
lang = "en"
text = "Writers"

[[message]]
elem = "message:de"
key = "window-title"
lang = "de"
text = "{de_title}"
"#
    )
}

fn setup(other_de_title: &str) -> Fakes {
    fakes_described(
        CompositorLimits::standard(),
        vec![
            (frontend(), read_text(&description("one", "Schreiber"))),
            (
                other_frontend(),
                read_text(&description("two", other_de_title)),
            ),
        ],
    )
}

fn title(scene: &Scene) -> String {
    let wanted = SlotName::parse("title").unwrap();
    match scene
        .root
        .slots
        .iter()
        .find(|s| s.name == wanted)
        .map(|s| &s.value)
    {
        Some(SlotValue::Text(t)) => t.as_str().to_owned(),
        other => panic!("a title was expected, got {other:?}"),
    }
}

/// The titles of the last `count` scenes the engine drew, oldest first.
fn last_titles(fake: &Fakes, count: usize) -> Vec<String> {
    let drawn = fake.engine.drawn();
    drawn[drawn.len() - count..].iter().map(title).collect()
}

#[test]
fn two_windows_of_one_frontend_follow_one_live_language_in_one_frame_step() {
    let fake = setup("Zwei");
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let first = view.open(request(&anna)).unwrap();
    let second = view.open_target(None, target_of(frontend())).unwrap();
    assert_eq!(last_titles(&fake, 2), ["Writers", "Writers"]);
    fake.views.set_language(Some("de"));
    let redrawn = view.redraw_all().unwrap();
    assert_eq!(redrawn.done, [first, second], "backmost first");
    assert_eq!(redrawn.failed, []);
    assert_eq!(
        last_titles(&fake, 2),
        ["Schreiber", "Schreiber"],
        "both windows show the new language, no reopen"
    );
}

#[test]
fn closing_the_second_window_leaves_the_first_following_the_language() {
    let fake = setup("Zwei");
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    let first = view.open(request(&anna)).unwrap();
    let second = view.open_target(None, target_of(frontend())).unwrap();
    view.close(second).unwrap();
    fake.views.set_language(Some("de"));
    let redrawn = view.redraw_all().unwrap();
    assert_eq!(redrawn.done, [first]);
    assert_eq!(last_titles(&fake, 1), ["Schreiber"]);
    fake.views.set_language(Some("en"));
    view.redraw_all().unwrap();
    assert_eq!(last_titles(&fake, 1), ["Writers"], "and back again");
}

/// A description source whose owner can lose a frontend after its window is open (the owner went away).
struct Losing {
    inner: FakeDescriptionSource,
    gone: Arc<Mutex<HashSet<FrontendRef>>>,
}

impl DescriptionSource for Losing {
    fn description(&self, frontend: &FrontendRef) -> Result<Resolved, EngineRefusal> {
        if self.gone.lock().unwrap().contains(frontend) {
            return Err(refuse(EngineCode::FrontendUnknown));
        }
        self.inner.description(frontend)
    }
}

type LosingPorts = PortSet<
    Losing,
    FakeDoor,
    FakeClock,
    TestDraw,
    SharedLink,
    FakeActionSink,
    FakeNonceSource,
    FakeViews,
>;

#[test]
fn a_window_that_cannot_be_drawn_is_reported_and_the_others_are_drawn_again() {
    let gone = Arc::new(Mutex::new(HashSet::new()));
    let source = Losing {
        inner: FakeDescriptionSource::new()
            .with(frontend(), read_text(&description("one", "Schreiber")))
            .with(other_frontend(), read_text(&description("two", "Zwei"))),
        gone: Arc::clone(&gone),
    };
    let engine = FakeEngineDraw::new();
    let blocks = DRAWN_BLOCKS
        .iter()
        .map(|b| BlockName::parse(b).unwrap())
        .collect();
    let views = FakeViews::new();
    let parts = Parts {
        descriptions: source,
        door: FakeDoor::new(),
        clock: FakeClock::new(),
        draw: Connection::new(
            RecordingDraw::new(engine.clone(), blocks),
            ConnectionAudience::Compositor,
        ),
        link: SharedLink(Arc::new(FakeModuleLink::new())),
        sink: FakeActionSink::new(),
        ids: FakeNonceSource::new(),
        views: views.clone(),
    };
    let compositor: Compositor<LosingPorts> = Compositor::new(
        parts,
        CompositorLimits::standard(),
        ComposeSettings::standard(),
    );
    let anna = person(1);
    let view = compositor.as_subject(anna.clone());
    let first = view.open(request(&anna)).unwrap();
    let second = view.open_target(None, target_of(other_frontend())).unwrap();
    let drawn_before = engine.drawn().len();
    // the owner of the second frontend goes away; the language changes
    gone.lock().unwrap().insert(other_frontend());
    views.set_language(Some("de"));
    let redrawn = view.redraw_all().unwrap();
    assert_eq!(redrawn.done, [first]);
    assert_eq!(redrawn.failed, [(second, EngineCode::FrontendUnknown)]);
    assert_eq!(
        engine.drawn().len(),
        drawn_before + 1,
        "only the window that could be drawn reached the engine"
    );
    assert_eq!(title(&engine.drawn().last().cloned().unwrap()), "Schreiber");
}

#[test]
fn a_views_port_that_knows_no_language_keeps_the_language_of_the_settings() {
    let fake = setup("Zwei");
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    view.open(request(&anna)).unwrap();
    view.redraw_all().unwrap();
    assert_eq!(last_titles(&fake, 1), ["Writers"]);
    fake.views.set_language(Some("de"));
    fake.views.set_language(None);
    view.redraw_all().unwrap();
    assert_eq!(
        last_titles(&fake, 1),
        ["Writers"],
        "None keeps the built setting (en)"
    );
}

const CLOCK: &str = r#"
schema = 4
kind = "frontend"
id = "clock"
extends = "net.freesynergy.Clock"
title = "window-title"

[[page]]
elem = "page:main"
page = "main"
frame = "app-window"
navigation = "single"

[[page.place]]
elem = "block:main/time"
at = "time"
block = "text"

[[page.place.bind]]
elem = "bind:time/1"
slot = "text"
nth = 0
view = "time-now"

[[message]]
elem = "message:en"
key = "window-title"
lang = "en"
text = "Clock"

[[message]]
elem = "message:de"
key = "window-title"
lang = "de"
text = "Uhr"
"#;

fn clock() -> Fakes {
    fakes_described(
        CompositorLimits::standard(),
        vec![(frontend(), read_text(CLOCK))],
    )
}

#[test]
fn redraw_changed_draws_only_the_windows_whose_scene_changed() {
    let fake = clock();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    fake.views.show("time-now", "12:00:00");
    let first = view.open(request(&anna)).unwrap();
    let second = view.open_target(None, target_of(frontend())).unwrap();
    let drawn = fake.engine.drawn().len();
    // nothing changed: nothing is drawn on the engine
    let nothing = view.redraw_changed().unwrap();
    assert_eq!((nothing.done.len(), nothing.failed.len()), (0, 0));
    assert_eq!(fake.engine.drawn().len(), drawn);
    // the clock ticks: both windows show the view, both change
    fake.views.show("time-now", "12:00:01");
    let ticked = view.redraw_changed().unwrap();
    assert_eq!(ticked.done, [first, second]);
    assert_eq!(fake.engine.drawn().len(), drawn + 2);
    // the same text again: nothing
    assert_eq!(view.redraw_changed().unwrap(), Redrawn::default());
    assert_eq!(fake.engine.drawn().len(), drawn + 2);
    // a language change draws both again, once
    fake.views.set_language(Some("de"));
    assert_eq!(view.redraw_changed().unwrap().done, [first, second]);
    assert_eq!(view.redraw_changed().unwrap(), Redrawn::default());
    assert_eq!(title(&fake.engine.drawn().last().cloned().unwrap()), "Uhr");
}

#[test]
fn redraw_changed_keeps_the_state_of_a_window_that_did_not_change() {
    let fake = clock();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    fake.views.show("time-now", "12:00:00");
    let first = view.open(request(&anna)).unwrap();
    let second = view.open_target(None, target_of(frontend())).unwrap();
    view.raise(first).unwrap();
    fake.views.show("time-now", "12:00:01");
    let redrawn = view.redraw_changed().unwrap();
    assert_eq!(
        redrawn.done,
        [second, first],
        "stacking order is kept: the raised window is in front"
    );
}
