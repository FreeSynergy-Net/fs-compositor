//! Keys: one spelling of a key combination for the shortcuts of the menu lines and for the key gestures an engine reports (modifiers in
//! the order `ctrl`, `alt`, `shift`, `meta`, then the key, all lower case, joined by `-`; a shortcut written `Ctrl+S` or `ctrl+s` and a
//! key gesture named `ctrl-s` are the same combination), the table of shortcuts of a description (one route per combination, a
//! duplicate or a key the trusted layer keeps is refused at compose) and the rule which keys a focused typing node takes.
//!
//! Pattern: Pure functions over the description; no state.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::{HashMap, HashSet};

use super::refusal::{ComposeCode, ComposeRefusal, refuse};
use super::routes::Route;
use super::settings::ComposeSettings;
use crate::description::{CommandName, Description, MenuKind, MenuLine};

const MODIFIERS: [&str; 4] = ["ctrl", "alt", "shift", "meta"];

/// Whether a normalized combination is kept by the trusted layer: the ONE table of the door (`fs-core-door-keys`: the OS chords, every `meta`
/// combination, a key that is not in the one spelling) or a key the settings add. Settings only add, never remove.
fn reserved(key: &str, settings: &ComposeSettings) -> bool {
    fs_core_door_keys::ReservedKeys::builtin().is_reserved(key)
        || settings.reserved_keys.iter().any(|extra| extra == key)
}

/// The aria-keyshortcuts names and the punctuation of a written shortcut, in the spelling of the key names of the engine contract.
const KEY_ALIASES: [(&str, &str); 24] = [
    ("esc", "escape"),
    ("return", "enter"),
    ("del", "delete"),
    ("spacebar", "space"),
    ("arrowleft", "arrow-left"),
    ("arrowright", "arrow-right"),
    ("arrowup", "arrow-up"),
    ("arrowdown", "arrow-down"),
    ("left", "arrow-left"),
    ("right", "arrow-right"),
    ("up", "arrow-up"),
    ("down", "arrow-down"),
    ("pageup", "page-up"),
    ("pagedown", "page-down"),
    (",", "comma"),
    (".", "period"),
    ("/", "slash"),
    (";", "semicolon"),
    ("'", "quote"),
    ("[", "bracket-left"),
    ("]", "bracket-right"),
    ("\\", "backslash"),
    ("=", "equal"),
    ("`", "backquote"),
];

/// The normal spelling of a key combination, or none when it has no key (empty, or only modifiers) or a modifier stands after the key.
///
/// A written shortcut is the aria-keyshortcuts grammar of the description format: `+` between the parts, the word `Primary` for the
/// modifier of the platform (`primary`: `ctrl` on Linux and Windows, `meta` on macOS; the compose setting `primary_modifier`), the key
/// names of aria (`Escape`, `ArrowLeft`, `F1`) and punctuation written as the character; a key gesture name is the same combination
/// joined by `-`. A key named `+` or `-` is written `plus` or `minus`.
#[must_use]
pub(crate) fn normalize(text: &str, primary: &str) -> Option<String> {
    let lower = text.trim().to_ascii_lowercase();
    let parts: Vec<&str> = lower
        .split(['+', '-'])
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect();
    let mut held = [false; 4];
    let mut key: Vec<&str> = Vec::new();
    for part in parts {
        let part = if part == "primary" { primary } else { part };
        match MODIFIERS.iter().position(|m| *m == part) {
            Some(index) if key.is_empty() => held[index] = true,
            // a modifier after the key (`s+ctrl`) is no combination
            Some(_) => return None,
            None => key.push(part),
        }
    }
    if key.is_empty() {
        return None;
    }
    let mut out: Vec<&str> = MODIFIERS
        .iter()
        .zip(held)
        .filter(|(_, held)| *held)
        .map(|(name, _)| *name)
        .collect();
    let joined = key.join("-");
    let aliased = KEY_ALIASES
        .iter()
        .find(|(from, _)| *from == joined)
        .map_or(joined.as_str(), |(_, to)| *to);
    out.push(aliased);
    Some(out.join("-"))
}

/// Whether a written shortcut names the modifier `Primary`.
fn uses_primary(text: &str) -> bool {
    text.to_ascii_lowercase()
        .split('+')
        .any(|part| part.trim() == "primary")
}

/// The editing keys a typing node takes (with no modifier but shift).
const EDITING: [&str; 10] = [
    "backspace",
    "delete",
    "arrow-left",
    "arrow-right",
    "arrow-up",
    "arrow-down",
    "home",
    "end",
    "enter",
    "space",
];
/// The clipboard and undo combinations a typing node takes.
const COMBOS: [&str; 6] = ["c", "v", "x", "a", "z", "y"];

/// Whether a focused node of a typing block takes this key (a normalized key): a printable key, an editing key (shift allowed), or a
/// clipboard combination. Any other key (`ctrl-s`, `f5`, `escape`) is not the node's and falls through to the window shortcuts.
#[must_use]
pub(crate) fn typing_takes(key: &str) -> bool {
    let parts: Vec<&str> = key.split('-').collect();
    let held = parts
        .iter()
        .take_while(|part| MODIFIERS.contains(part))
        .count();
    // a combination of nothing but modifiers has no key; the base is what follows the modifiers
    let modifiers = parts[..held].join("-");
    let base = parts[held..].join("-");
    if base.is_empty() {
        return false;
    }
    match modifiers.as_str() {
        "" | "shift" => base.chars().count() == 1 || EDITING.contains(&base.as_str()),
        "ctrl" => COMBOS.contains(&base.as_str()),
        _ => false,
    }
}

fn walk(
    lines: &[MenuLine],
    selection: bool,
    description: &Description,
    settings: &ComposeSettings,
    table: &mut HashMap<String, Route>,
    seen: &mut HashSet<String>,
) -> Result<(), ComposeRefusal> {
    for line in lines {
        let selection = selection || super::menu::needs_selection(line.on.as_ref());
        if let Some(shortcut) = &line.shortcut {
            let bad = || refuse(ComposeCode::ShortcutBad, "key", shortcut.as_str());
            let key = normalize(shortcut.as_str(), &settings.primary).ok_or_else(bad)?;
            // `Primary` is the platform's own modifier, not the OS key: the table of the door is asked with `Primary` as `ctrl`
            let written = normalize(shortcut.as_str(), "ctrl").ok_or_else(bad)?;
            if reserved(&written, settings)
                || reserved(&key, settings) && !uses_primary(shortcut.as_str())
            {
                return Err(refuse(ComposeCode::ShortcutReserved, "key", &key));
            }
            if !seen.insert(key.clone()) {
                return Err(refuse(ComposeCode::ShortcutDuplicate, "key", &key));
            }
            if let (MenuKind::Command, Some((source, command))) = (line.kind, &line.command) {
                let route = Route {
                    source: *source,
                    record: None,
                    command: command.clone(),
                    confirm: line.confirm || confirm_of(description, *source, command),
                    needs_selection: selection,
                };
                table.insert(key, route);
            }
        }
        walk(
            &line.children,
            selection,
            description,
            settings,
            table,
            seen,
        )?;
    }
    Ok(())
}

/// The confirm word of a command: the one of the action that declares the same command of the same source.
pub(crate) fn confirm_of(description: &Description, source: u32, command: &CommandName) -> bool {
    description
        .actions
        .iter()
        .any(|a| a.source == source && &a.command == command && a.confirm)
}

/// The shortcuts of a description: one route per combination, whether the menu is open or not.
///
/// # Errors
/// `shortcut-bad`, `shortcut-reserved` and `shortcut-duplicate` (see [`ComposeCode`]).
pub(crate) fn shortcut_table(
    description: &Description,
    settings: &ComposeSettings,
) -> Result<HashMap<String, Route>, ComposeRefusal> {
    let mut table = HashMap::new();
    let mut seen = HashSet::new();
    walk(
        &description.menu,
        false,
        description,
        settings,
        &mut table,
        &mut seen,
    )?;
    Ok(table)
}

#[cfg(test)]
mod tests {
    use super::{normalize as normalize_with, typing_takes};

    fn normalize(text: &str) -> Option<String> {
        normalize_with(text, "ctrl")
    }

    #[test]
    fn one_spelling_for_a_combination() {
        assert_eq!(normalize("Ctrl+S").as_deref(), Some("ctrl-s"));
        assert_eq!(normalize("ctrl-s").as_deref(), Some("ctrl-s"));
        assert_eq!(normalize("shift+ctrl+s").as_deref(), Some("ctrl-shift-s"));
        assert_eq!(
            normalize("meta+alt+ctrl+x").as_deref(),
            Some("ctrl-alt-meta-x")
        );
        assert_eq!(normalize("page-down").as_deref(), Some("page-down"));
        assert_eq!(normalize("f2").as_deref(), Some("f2"));
        assert_eq!(normalize("ctrl+"), None);
        assert_eq!(normalize(""), None);
        assert_eq!(normalize("ctrl+shift"), None);
        assert_eq!(
            normalize("s+ctrl"),
            None,
            "a modifier after the key is no combination"
        );
    }

    /// The rule of row `CM3b`: a focused typing node takes what is typed (plain and shifted characters, editing keys, the clipboard combinations); a
    /// combination with any other modifier, a function key and escape are not typing and fall through to the window shortcuts.
    #[test]
    fn a_typing_node_takes_typing_keys_and_lets_the_shortcuts_through() {
        for typed in [
            "s",
            "shift-s",
            "7",
            "backspace",
            "enter",
            "arrow-left",
            "shift-arrow-right",
            "ctrl-c",
            "ctrl-v",
            "ctrl-a",
            "ctrl-z",
            "space",
        ] {
            assert!(typing_takes(typed), "{typed} is typing");
        }
        for shortcut in [
            "ctrl-s",
            "ctrl-shift-a",
            "ctrl-alt-s",
            "f2",
            "escape",
            "alt-s",
            "meta-c",
            "ctrl-o",
        ] {
            assert!(!typing_takes(shortcut), "{shortcut} is a shortcut");
        }
    }
}
