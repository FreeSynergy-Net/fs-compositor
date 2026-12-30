//! Shared helpers of the window table tests: persons, two frontends with real descriptions, a compositor built from the fakes of the
//! kit and short helpers for requests and refusal codes.
//!
//! Pattern: Test fixture builder.
//!
//! Written with AI help (Claude Sonnet 5.5).
#![allow(dead_code)] // each test file uses a part

pub mod grid;
pub mod menu;

use fs_core_compositor::compose::{ComposeSettings, SharedTexts};
use fs_core_compositor::description::{
    Description, KnownBlocks, Name, ReadLimits, read_description,
};
use fs_core_compositor::windows::{
    Compositor, CompositorLimits, Connection, Parts, PortSet, StampedView,
};
use fs_core_compositor_contract::{
    ActorRef, EngineCode, EngineRefusal, FrontendRef, OpenWindow, Target,
};
use fs_core_compositor_kit::{
    FakeActionSink, FakeClock, FakeDescriptionSource, FakeDoor, FakeModuleLink, FakeNonceSource,
    FakeViews, RecordingDraw, SharedLink,
};
use fs_core_engine::{BlockName, ConnectionAudience, Scene, SlotName, SlotValue};
use fs_core_engine_kit::FakeEngineDraw;
use fs_core_value::{PartyKind, PersonRef, Reference};

pub type TestDraw = Connection<RecordingDraw<FakeEngineDraw>>;
pub type TestPorts = PortSet<
    FakeDescriptionSource,
    FakeDoor,
    FakeClock,
    TestDraw,
    SharedLink,
    FakeActionSink,
    FakeNonceSource,
    FakeViews,
>;
pub type TestCompositor = Compositor<TestPorts>;
pub type TestView = StampedView<TestPorts>;

/// The blocks the fake engine says it can draw in these tests (the frames, the container words and the item block).
pub const DRAWN_BLOCKS: [&str; 14] = [
    "menu-bar",
    "menu-entry",
    "workbench",
    "app-window",
    "detail-page",
    "split",
    "tabs",
    "item",
    "tile-grid",
    "empty-state",
    "list",
    "form-field",
    "text",
    "table",
];

/// The fakes a test may want to steer or read after the compositor is built.
pub struct Fakes {
    pub compositor: TestCompositor,
    pub door: FakeDoor,
    pub clock: FakeClock,
    /// The wrapper around the engine: the log of draws and forgets by target.
    pub draw: RecordingDraw<FakeEngineDraw>,
    /// The engine itself: the scenes it drew.
    pub engine: FakeEngineDraw,
    pub sink: FakeActionSink,
    pub link: std::sync::Arc<FakeModuleLink>,
    /// The live views: a test sets what a named view shows.
    pub views: FakeViews,
}

pub fn reference(text: &str) -> Reference {
    Reference::parse(text).expect("a valid reference")
}

pub fn person(last: u8) -> PersonRef {
    PersonRef {
        id: reference(&format!(
            "urn:uuid:0190a000-0000-7000-8000-0000000000{last:02}"
        )),
        kind: PartyKind::Person,
        frozen_copy: None,
    }
}

/// The calendar frontend (known to the description source of the tests).
pub fn frontend() -> FrontendRef {
    FrontendRef(reference("urn:fs:frontend:calendar:1"))
}

/// The tasks frontend (known to the description source of the tests).
pub fn other_frontend() -> FrontendRef {
    FrontendRef(reference("urn:fs:frontend:tasks:1"))
}

/// A frontend nobody describes.
pub fn unknown_frontend() -> FrontendRef {
    FrontendRef(reference("urn:fs:frontend:nowhere:1"))
}

pub fn request(who: &PersonRef) -> OpenWindow {
    OpenWindow::new(frontend(), ActorRef(who.clone()))
}

pub fn target_of(frontend: FrontendRef) -> Target {
    let mut target = Target::of_kind(reference("urn:fs:kind:task"));
    target.frontend = Some(frontend);
    target
}

pub fn target() -> Target {
    target_of(frontend())
}

pub fn code<T: std::fmt::Debug>(result: Result<T, EngineRefusal>) -> EngineCode {
    result.unwrap_err().code()
}

/// The shared pack of the shell texts as the host would build it (test data only): the keys of the standard lines in two languages.
pub fn shell_pack() -> SharedTexts {
    [
        ("shell-menu-program", "en", "Program"),
        ("shell-menu-program", "de", "Programm"),
        ("shell-quit", "en", "Quit"),
        ("shell-quit", "de", "Beenden"),
    ]
    .iter()
    .fold(SharedTexts::new(), |pack, (key, lang, text)| {
        pack.with(Name::parse(key).unwrap(), Name::parse(lang).unwrap(), text)
    })
}

/// Reads a description from text with the blocks of [`DRAWN_BLOCKS`] as the known ones.
pub fn read_text(text: &str) -> Description {
    let known = KnownBlocks::from_names(DRAWN_BLOCKS).unwrap();
    read_description(text, &known, ReadLimits::default()).expect("the description reads")
}

/// The real description of a derived schema-4 frontend, read from the fixtures of the description tests.
pub fn description() -> Description {
    let text = std::fs::read_to_string(format!(
        "{}/tests/fixtures/derived-capture-no-exec.toml",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    read_text(&text)
}

/// A compositor with the standard limits.
pub fn fakes() -> Fakes {
    fakes_with(CompositorLimits::standard())
}

/// A compositor with chosen limits; the calendar and tasks frontends are known, the door allows everyone.
pub fn fakes_with(limits: CompositorLimits) -> Fakes {
    fakes_described(
        limits,
        vec![
            (frontend(), description()),
            (other_frontend(), description()),
        ],
    )
}

/// A compositor with chosen limits and chosen descriptions.
pub fn fakes_described(
    limits: CompositorLimits,
    described: Vec<(FrontendRef, Description)>,
) -> Fakes {
    fakes_full(
        limits,
        described,
        FakeEngineDraw::new(),
        ConnectionAudience::Compositor,
        FakeNonceSource::new(),
    )
}

/// As `fakes_described`, with a chosen engine and the audience of the connection to it.
pub fn fakes_full(
    limits: CompositorLimits,
    described: Vec<(FrontendRef, Description)>,
    engine: FakeEngineDraw,
    audience: ConnectionAudience,
    ids: FakeNonceSource,
) -> Fakes {
    let source = described.into_iter().fold(
        FakeDescriptionSource::new(),
        |source, (frontend, description)| source.with(frontend, description),
    );
    let (door, clock, sink) = (FakeDoor::new(), FakeClock::new(), FakeActionSink::new());
    let views = FakeViews::new();
    let blocks = DRAWN_BLOCKS
        .iter()
        .map(|b| BlockName::parse(b).unwrap())
        .collect();
    let draw = RecordingDraw::new(engine.clone(), blocks);
    let link = std::sync::Arc::new(FakeModuleLink::new());
    let parts = Parts {
        descriptions: source,
        door: door.clone(),
        clock: clock.clone(),
        draw: Connection::new(draw.clone(), audience),
        link: SharedLink(link.clone()),
        sink: sink.clone(),
        ids,
        views: views.clone(),
    };
    let compositor = Compositor::new(
        parts,
        limits,
        ComposeSettings::standard().with_shared_texts(shell_pack()),
    );
    Fakes {
        compositor,
        door,
        clock,
        draw,
        engine,
        sink,
        link,
        views,
    }
}

/// The title of a drawn scene (the slot `title` of its root).
pub fn title(scene: &Scene) -> String {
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
