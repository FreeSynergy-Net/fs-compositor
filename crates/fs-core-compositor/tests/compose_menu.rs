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
use fs_core_format_shortcut::Platform;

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
        ..MenuState::default()
    };
    assert_eq!(routes(disabled, ComposeSettings::standard()), Ok(0));
    let enabled = MenuState {
        selected: true,
        open,
        ..MenuState::default()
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
        ..MenuState::default()
    };
    assert_eq!(routes(closed, ComposeSettings::standard()), Ok(0));
}

#[test]
fn a_menu_nested_deeper_than_the_setting_is_refused() {
    let open = MenuState {
        selected: true,
        open: vec![id("menu:1"), id("menu:1.1")],
        ..MenuState::default()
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

#[test]
fn the_reserved_floor_cannot_be_shrunk_by_a_setting_and_a_setting_can_add() {
    let shrunk = ComposeSettings::standard().with_reserved_keys(Vec::new());
    for chord in [
        "ctrl+alt+delete",
        "ctrl+alt+backspace",
        "ctrl+alt+escape",
        "meta+l",
        "ctrl+meta+d",
    ] {
        assert_eq!(
            routes_with(chord, shrunk.clone()),
            Err(ComposeCode::ShortcutReserved),
            "{chord}"
        );
    }
    assert_eq!(routes_with("ctrl+o", shrunk), Ok(0));
    let added = ComposeSettings::standard().with_reserved_keys(vec!["ctrl-q".to_owned()]);
    assert_eq!(
        routes_with("Ctrl+Q", added.clone()),
        Err(ComposeCode::ShortcutReserved)
    );
    assert_eq!(
        routes_with("ctrl+alt+delete", added),
        Err(ComposeCode::ShortcutReserved),
        "the floor stays when a setting adds keys"
    );
}

#[test]
fn a_modifier_after_the_key_is_no_shortcut() {
    assert_eq!(
        with_shortcuts("s+ctrl", "ctrl+d"),
        Err(ComposeCode::ShortcutBad)
    );
}

#[test]
fn an_opener_line_counts_in_the_duplicate_check() {
    let text = NESTED
        .replace("on = \"selected\"\n", "key = \"ctrl+m\"\n")
        .replace(
            "command = \"tasks.open\"",
            "command = \"tasks.open\"\nkey = \"ctrl+m\"",
        );
    let known = KnownBlocks::from_names(["app-window", "text"]).unwrap();
    let mut case = Case::tasks();
    case.description = read_description(&text, &known, ReadLimits::default()).unwrap();
    case.forms = Vec::new();
    case.supported = menu_blocks(&["app-window", "text", "menu-bar", "menu-entry"]);
    assert_eq!(
        compose(&case.input()).map(|_| ()).map_err(|r| r.code()),
        Err(ComposeCode::ShortcutDuplicate)
    );
}

fn menu_blocks(names: &[&str]) -> BlockSupport {
    BlockSupport::from_capabilities(&EngineCapabilities {
        blocks: names.iter().map(|b| BlockName::parse(b).unwrap()).collect(),
        max_size: MaxSize {
            width: 4096,
            height: 4096,
        },
        formats: vec![FrameFormat::Png],
    })
}

fn routes_with(chord: &str, settings: ComposeSettings) -> Result<usize, ComposeCode> {
    let text = NESTED.replace("on = \"selected\"\n", "").replace(
        "command = \"tasks.open\"",
        &format!("command = \"tasks.open\"\nkey = \"{chord}\""),
    );
    let known = KnownBlocks::from_names(["app-window", "text"]).unwrap();
    let mut case = Case::tasks();
    case.description = read_description(&text, &known, ReadLimits::default()).unwrap();
    case.forms = Vec::new();
    case.supported = menu_blocks(&["app-window", "text", "menu-bar", "menu-entry"]);
    case.settings = settings;
    compose(&case.input())
        .map(|composed| composed.route_count())
        .map_err(|refusal| refusal.code())
}

fn walk(node: &fs_core_engine_contract::Node, out: &mut Vec<String>) {
    out.push(node.block.as_str().to_owned());
    node.children.iter().for_each(|child| walk(child, out));
}

fn node_blocks(supported: &[&str]) -> Result<Vec<String>, ComposeCode> {
    let known = KnownBlocks::from_names(["app-window", "text"]).unwrap();
    let mut case = Case::tasks();
    case.description = read_description(NESTED, &known, ReadLimits::default()).unwrap();
    case.forms = Vec::new();
    case.supported = menu_blocks(supported);
    case.menu = MenuState {
        selected: true,
        open: vec![id("menu:1")],
        ..MenuState::default()
    };
    let composed = compose(&case.input()).map_err(|refusal| refusal.code())?;
    let mut all = Vec::new();
    walk(&composed.scene().root, &mut all);
    Ok(all)
}

#[test]
fn m4_an_engine_without_the_menu_blocks_gets_the_named_fallbacks_and_never_a_block_it_lacks() {
    let blocks = node_blocks(&["app-window", "text", "list", "item"]).unwrap();
    assert!(
        blocks.iter().any(|b| b == "list"),
        "the bar as a list: {blocks:?}"
    );
    assert!(
        blocks.iter().any(|b| b == "item"),
        "the entries as items: {blocks:?}"
    );
    assert!(!blocks.iter().any(|b| b.starts_with("menu-")), "{blocks:?}");
    let with = node_blocks(&[
        "app-window",
        "text",
        "menu-bar",
        "menu-entry",
        "list",
        "item",
    ])
    .unwrap();
    assert!(with.iter().any(|b| b == "menu-bar") && with.iter().any(|b| b == "menu-entry"));
}

#[test]
fn m4_no_block_and_no_fallback_is_refused_with_a_code() {
    assert_eq!(
        node_blocks(&["app-window", "text"]),
        Err(ComposeCode::BlockUnsupported)
    );
    assert_eq!(
        node_blocks(&["app-window", "text", "list"]),
        Err(ComposeCode::BlockUnsupported),
        "the entries have no fallback either"
    );
}

#[test]
fn the_primary_modifier_is_a_typed_platform_and_windows_is_a_value_of_its_own() {
    let windows = ComposeSettings::standard().with_primary_modifier(Platform::Windows);
    assert_eq!(
        routes_with("Primary+O", windows.clone()),
        Ok(0),
        "Primary on Windows is ctrl"
    );
    assert_eq!(
        routes_with("Meta+L", windows),
        Err(ComposeCode::ShortcutReserved)
    );
}

#[test]
fn primary_is_the_modifier_of_the_platform_and_never_the_os_key() {
    assert_eq!(routes_with("Primary+O", ComposeSettings::standard()), Ok(0));
    let mac = ComposeSettings::standard().with_primary_modifier(Platform::Apple);
    assert_eq!(
        routes_with("Primary+O", mac.clone()),
        Ok(0),
        "Primary on macOS is meta, but it is the platform's own modifier, not the OS key"
    );
    assert_eq!(
        routes_with("Meta+L", mac),
        Err(ComposeCode::ShortcutReserved),
        "a meta written out is the OS key"
    );
    assert_eq!(routes_with("F1", ComposeSettings::standard()), Ok(0));
    assert_eq!(routes_with("Primary+,", ComposeSettings::standard()), Ok(0));
}

#[test]
fn a_chord_of_the_table_is_refused_on_a_platform_also_when_written_with_primary() {
    let mac = ComposeSettings::standard()
        .with_primary_modifier(Platform::Apple)
        .with_reserved_keys(vec!["meta-tab".to_owned()]);
    assert_eq!(
        routes_with("Primary+Tab", mac),
        Err(ComposeCode::ShortcutReserved),
        "Primary+Tab is meta-tab on a Mac: a chord, so no exception of Primary lifts it"
    );
}

#[test]
fn the_keys_that_move_the_focus_are_no_menu_shortcuts() {
    for key in ["Tab", "Shift+Tab"] {
        assert_eq!(
            routes_with(key, ComposeSettings::standard()),
            Err(ComposeCode::ShortcutReserved),
            "{key}"
        );
    }
}
