//! Rows of `redraw_changed`: only the windows whose scene changed are drawn again (a view text, the live language); a window that did not
//! change keeps its state and the stacking order.
//!
//! Pattern: Example-based rows over the window table and the fakes of the ports.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod windows_support;

use fs_engine_compositor::windows::{CompositorLimits, Redrawn};
use fs_engine_compositor_contract::Engine;
use windows_support::{
    Fakes, fakes_described, frontend, person, read_text, request, target_of, title,
};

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
