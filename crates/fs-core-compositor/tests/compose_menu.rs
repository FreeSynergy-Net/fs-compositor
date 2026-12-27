//! Rows of the menu in the pure function `compose`: a disabled line disables every line below it (no route for a command there), the
//! lines below a closed line do not exist, and a menu nested deeper than the setting `menu_depth` is refused.
//!
//! Pattern: Example-based rows over `compose` with a window-local `MenuState`.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;

use compose_support::Case;
use fs_core_compositor::compose::{BlockSupport, ComposeCode, ComposeSettings, MenuState, compose};
use fs_core_compositor::description::{ElementId, KnownBlocks, ReadLimits, read_description};
use fs_core_engine_contract::{BlockName, EngineCapabilities, FrameFormat, MaxSize};

const NESTED: &str = r#"
schema = 4
kind = "frontend"
id = "nested-menu"
extends = "net.freesynergy.Tasks"
title = "nested-title"

[[source]]
elem = "source:1"
n = 1
contract = "tasks@>=0.0.1, <0.2.0"
type = "Task"
scope = "all"

[[menu]]
elem = "menu:1"
kind = "menu"
label = "nested-file"
on = "selected"

[[menu.entries]]
elem = "menu:1.0"
kind = "command"
label = "nested-open"
source = 1
command = "tasks.open"

[[menu.entries]]
elem = "menu:1.1"
kind = "menu"
label = "nested-more"

[[menu.entries.entries]]
elem = "menu:1.1.0"
kind = "command"
label = "nested-deep"
source = 1
command = "tasks.deep"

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
elem = "message:title"
key = "nested-title"
lang = "en"
text = "Nested"
"#;

fn id(word: &str) -> ElementId {
    ElementId::parse(word).unwrap()
}

fn case(menu: MenuState) -> (Case, MenuState) {
    let mut case = Case::tasks();
    let known = KnownBlocks::from_names(["app-window", "text"]).unwrap();
    case.description = read_description(NESTED, &known, ReadLimits::default()).unwrap();
    case.forms = Vec::new();
    case.supported = BlockSupport::from_capabilities(&EngineCapabilities {
        blocks: ["app-window", "text", "menu-bar", "menu-entry"]
            .iter()
            .map(|b| BlockName::parse(b).unwrap())
            .collect(),
        max_size: MaxSize {
            width: 4096,
            height: 4096,
        },
        formats: vec![FrameFormat::Png],
    });
    (case, menu)
}

fn routes(menu: MenuState, settings: ComposeSettings) -> Result<usize, ComposeCode> {
    let (mut case, menu) = case(menu);
    case.settings = settings;
    case.menu = menu;
    compose(&case.input())
        .map(|composed| composed.route_count())
        .map_err(|refusal| refusal.code())
}

#[test]
fn a_disabled_line_disables_every_line_below_it() {
    let open = vec![id("menu:1")];
    let disabled = MenuState {
        selected: false,
        open: open.clone(),
    };
    assert_eq!(routes(disabled, ComposeSettings::standard()), Ok(0));
    let enabled = MenuState {
        selected: true,
        open,
    };
    assert_eq!(
        routes(enabled, ComposeSettings::standard()),
        Ok(1),
        "with a selection the command below the line has its route (the menu line below it is an opener, not a route)"
    );
}

#[test]
fn the_lines_below_a_closed_line_have_no_node_and_no_route() {
    let closed = MenuState {
        selected: true,
        open: Vec::new(),
    };
    assert_eq!(routes(closed, ComposeSettings::standard()), Ok(0));
}

#[test]
fn a_menu_nested_deeper_than_the_setting_is_refused() {
    let open = MenuState {
        selected: true,
        open: vec![id("menu:1"), id("menu:1.1")],
    };
    assert_eq!(
        routes(open.clone(), ComposeSettings::standard().with_menu_depth(2)),
        Err(ComposeCode::MenuTooDeep)
    );
    assert_eq!(
        routes(open, ComposeSettings::standard().with_menu_depth(3)),
        Ok(2)
    );
}

fn with_shortcuts(first: &str, second: &str) -> Result<usize, ComposeCode> {
    let text = NESTED
        .replace("on = \"selected\"\n", "")
        .replace(
            "command = \"tasks.open\"",
            &format!("command = \"tasks.open\"\nkey = \"{first}\""),
        )
        .replace(
            "command = \"tasks.deep\"",
            &format!("command = \"tasks.deep\"\nkey = \"{second}\""),
        );
    let mut case = Case::tasks();
    let known = KnownBlocks::from_names(["app-window", "text"]).unwrap();
    case.description = read_description(&text, &known, ReadLimits::default()).unwrap();
    case.forms = Vec::new();
    case.supported = BlockSupport::from_capabilities(&EngineCapabilities {
        blocks: ["app-window", "text", "menu-bar", "menu-entry"]
            .iter()
            .map(|b| BlockName::parse(b).unwrap())
            .collect(),
        max_size: MaxSize {
            width: 4096,
            height: 4096,
        },
        formats: vec![FrameFormat::Png],
    });
    compose(&case.input())
        .map(|composed| composed.route_count())
        .map_err(|refusal| refusal.code())
}

#[test]
fn m3_two_lines_with_the_same_shortcut_are_refused_never_first_wins() {
    assert_eq!(with_shortcuts("ctrl+o", "ctrl+d"), Ok(0));
    assert_eq!(
        with_shortcuts("Ctrl+S", "ctrl+s"),
        Err(ComposeCode::ShortcutDuplicate),
        "the spelling does not matter"
    );
    assert_eq!(
        with_shortcuts("shift+ctrl+s", "ctrl+shift+s"),
        Err(ComposeCode::ShortcutDuplicate),
        "nor the order of the modifiers"
    );
}

#[test]
fn m5_a_key_the_trusted_layer_keeps_is_refused_from_one_data_list() {
    assert_eq!(
        with_shortcuts("ctrl+alt+delete", "ctrl+d"),
        Err(ComposeCode::ShortcutReserved)
    );
    assert_eq!(
        with_shortcuts("alt+ctrl+escape", "ctrl+d"),
        Err(ComposeCode::ShortcutReserved)
    );
}

#[test]
fn a_shortcut_without_a_key_is_refused() {
    assert_eq!(
        with_shortcuts("ctrl+", "ctrl+d"),
        Err(ComposeCode::ShortcutBad)
    );
}
