//! Rows of the shortcuts of the menu in the pure function `compose`: two lines with the same shortcut are refused, a key the trusted
//! layer keeps is refused from the one data list (a chord of the door table also when it is written with `Primary`), the modifier
//! `Primary` is the platform's own, and the keys that move the focus are no menu shortcuts.
//!
//! Pattern: Example-based rows over `compose`.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod compose_support;

use compose_support::{Case, NESTED, menu_blocks};
use fs_compositor::compose::{BlockSupport, ComposeCode, ComposeSettings, compose};
use fs_compositor::description::{KnownBlocks, ReadLimits, read_description};
use fs_core_engine_contract::{BlockName, EngineCapabilities, FrameFormat, MaxSize};
use fs_object_shortcut::{Platform, Shortcut};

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
        looks: Vec::new(),
        profile: fs_core_engine_contract::EngineProfile::default(),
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
    let added =
        ComposeSettings::standard().with_reserved_keys(vec![Shortcut::parse("Control+Q").unwrap()]);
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
        Ok(0),
        "Meta is Cmd on macOS: not a reserved modifier there, only the chords of the table are"
    );
    assert_eq!(routes_with("F1", ComposeSettings::standard()), Ok(0));
    assert_eq!(routes_with("Primary+,", ComposeSettings::standard()), Ok(0));
}

#[test]
fn a_chord_of_the_table_is_refused_on_its_platform_also_when_written_with_primary() {
    let mac = ComposeSettings::standard().with_primary_modifier(Platform::Apple);
    for chord in ["Primary+Tab", "Primary+Q", "Meta+Space", "Primary+Space"] {
        assert_eq!(
            routes_with(chord, mac.clone()),
            Err(ComposeCode::ShortcutReserved),
            "{chord} is a chord of the table on macOS (Cmd+Tab, Cmd+Q, Cmd+Space)"
        );
    }
    assert_eq!(
        routes_with("Primary+S", mac),
        Ok(0),
        "Primary+S is Cmd+S on macOS: free"
    );
    for platform in [Platform::Linux, Platform::Windows] {
        let settings = ComposeSettings::standard().with_primary_modifier(platform);
        assert_eq!(
            routes_with("Primary+Tab", settings.clone()),
            Ok(0),
            "Ctrl+Tab is free"
        );
        assert_eq!(routes_with("Primary+S", settings), Ok(0));
    }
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
