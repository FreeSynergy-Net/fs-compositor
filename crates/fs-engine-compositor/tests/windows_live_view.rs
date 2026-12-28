//! Rows of the live view: a slot bound to a view by name shows the text the view shows at the moment of the draw; a view that shows
//! nothing leaves the slot empty; every new draw asks again (the rate of a changing view is the rate of the draws); the compositor
//! knows no view, program or module by name (the names are data of the description and of the fake).
//!
//! Pattern: Example-based rows over fakes of the ports.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod windows_support;

use fs_core_engine_contract::{SlotName, SlotValue};
use fs_engine_compositor::description::{
    DescriptionCode, KnownBlocks, ReadLimits, read_description,
};
use fs_engine_compositor::windows::CompositorLimits;
use fs_engine_compositor_contract::{Engine, LookRef, Size, SizeCeiling};
use windows_support::{
    DRAWN_BLOCKS, Fakes, fakes_described, frontend, person, read_text, reference, request, target,
};

const PLAIN: &str = r#"
schema = 4
kind = "frontend"
id = "plain-view"
extends = "net.freesynergy.Plain"
title = "plain-title"

[[page]]
elem = "page:main"
page = "main"
frame = "app-window"
navigation = "single"

[[page.place]]
elem = "block:main/shown"
at = "shown"
block = "text"

[[page.place.bind]]
elem = "bind:shown/1"
slot = "text"
nth = 0
view = "shown-now"

[[page.place.bind]]
elem = "bind:shown/2"
slot = "style"
nth = 0
view = "shown-style"

[[message]]
elem = "message:title"
key = "plain-title"
lang = "en"
text = "Plain"
"#;

fn setup() -> Fakes {
    fakes_described(
        CompositorLimits::standard(),
        vec![(frontend(), read_text(PLAIN))],
    )
}

fn shown(fake: &Fakes, slot: &str) -> Option<String> {
    let scene = fake
        .engine
        .drawn()
        .last()
        .cloned()
        .expect("a scene was drawn");
    let node = &scene.root.children[0];
    let wanted = SlotName::parse(slot).unwrap();
    match node
        .slots
        .iter()
        .find(|s| s.name == wanted)
        .map(|s| &s.value)
    {
        Some(SlotValue::Text(text)) => Some(text.as_str().to_owned()),
        Some(other) => panic!("a text was expected, got {other:?}"),
        None => None,
    }
}

fn render(fake: &Fakes, anna: &fs_core_value::PersonRef) {
    let view = fake.compositor.as_subject(anna.clone());
    let size = Size::new(200, 100, SizeCeiling::new(4096).unwrap()).unwrap();
    view.render(target(), size, LookRef(reference("urn:fs:look:default")))
        .unwrap();
}

#[test]
fn a_bound_slot_shows_the_text_of_the_view_and_a_new_draw_shows_the_new_text() {
    let fake = setup();
    let anna = person(1);
    fake.views.show("shown-now", "12:00:00");
    fake.views.show("shown-style", "mono");
    render(&fake, &anna);
    assert_eq!(shown(&fake, "text").as_deref(), Some("12:00:00"));
    assert_eq!(shown(&fake, "style").as_deref(), Some("mono"));
    fake.views.show("shown-now", "12:00:01");
    render(&fake, &anna);
    assert_eq!(shown(&fake, "text").as_deref(), Some("12:00:01"));
    let drawn = fake.engine.drawn();
    assert_ne!(drawn[0], drawn[1], "a new time is a new scene");
}

#[test]
fn a_window_opened_with_a_view_shows_it_at_open() {
    let fake = setup();
    let anna = person(1);
    fake.views.show("shown-now", "07:30:00");
    let view = fake.compositor.as_subject(anna.clone());
    view.open(request(&anna)).unwrap();
    assert_eq!(shown(&fake, "text").as_deref(), Some("07:30:00"));
}

#[test]
fn a_view_that_shows_nothing_leaves_the_slot_empty_and_the_window_still_opens() {
    let fake = setup();
    let anna = person(1);
    let view = fake.compositor.as_subject(anna.clone());
    view.open(request(&anna)).unwrap();
    assert_eq!(shown(&fake, "text"), None);
    assert_eq!(shown(&fake, "style"), None);
}

#[test]
fn a_bind_names_one_selector_only() {
    let both = PLAIN.replace("view = \"shown-now\"", "view = \"shown-now\"\nlock = true");
    let known = KnownBlocks::from_names(DRAWN_BLOCKS).unwrap();
    let refused = read_description(&both, &known, ReadLimits::default()).unwrap_err();
    assert_eq!(refused.code(), DescriptionCode::BindSelectorTwice);
}

#[test]
fn an_ai_seat_reads_views_with_its_own_ceiling_not_the_rights_of_the_person() {
    use fs_engine_compositor::windows::{Actor, ActorKind, ActorName};
    let fake = setup();
    let anna = person(1);
    fake.views.show("shown-now", "12:00:00");
    fake.views.hide_from_ai("shown-now");
    let ai = Actor::new(ActorKind::Ai, ActorName::parse("assistant").unwrap());
    fake.compositor
        .as_delegated(anna.clone(), ai)
        .open(request(&anna))
        .unwrap();
    assert_eq!(shown(&fake, "text"), None, "the AI seat sees no text");
    fake.compositor
        .as_subject(anna.clone())
        .open(request(&anna))
        .unwrap();
    assert_eq!(shown(&fake, "text").as_deref(), Some("12:00:00"));
}

#[test]
fn a_text_the_display_refuses_leaves_the_slot_empty_and_the_window_still_draws() {
    let fake = setup();
    let anna = person(1);
    fake.views.show("shown-now", "");
    fake.views.show("shown-style", &"x".repeat(100_000));
    fake.compositor
        .as_subject(anna.clone())
        .open(request(&anna))
        .unwrap();
    assert_eq!(shown(&fake, "text"), None);
    assert_eq!(shown(&fake, "style"), None);
}
