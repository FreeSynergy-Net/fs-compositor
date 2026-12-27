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
use fs_core_format_shortcut::{Platform, Shortcut};

use crate::description::{CommandName, Description, MenuKind, MenuLine};

const MODIFIERS: [&str; 4] = ["ctrl", "alt", "shift", "meta"];

/// Whether a normalized combination is kept by the trusted layer: the ONE table of the door (`fs-core-door-keys`: the OS chords, every `meta`
/// combination, a key that is not in the one spelling) or a key the settings add. Settings only add, never remove.
/// The keys that move the focus: the window's own, never a menu shortcut.
const FOCUS_KEYS: [&str; 2] = ["tab", "shift-tab"];

/// Whether a combination is one of the CHORDS kept: a chord of the door table or a key the settings add. A chord is kept on every platform,
/// also when it is written with `Primary` (the exception of `Primary` lifts the rule of the reserved modifier only).
fn chord_kept(key: &str, settings: &ComposeSettings) -> bool {
    fs_core_door_keys::ReservedKeys::builtin()
        .chords()
        .iter()
        .any(|chord| chord == key)
        || settings.reserved_keys.iter().any(|extra| extra == key)
}

fn reserved(key: &str, settings: &ComposeSettings) -> bool {
    FOCUS_KEYS.contains(&key)
        || chord_kept(key, settings)
        || fs_core_door_keys::ReservedKeys::builtin().is_reserved(key)
}

/// The punctuation of a written shortcut in the spelling of the key names of the engine contract.
const PUNCTUATION: [(&str, &str); 14] = [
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
    ("-", "minus"),
    ("+", "plus"),
    (" ", "space"),
    ("\t", "tab"),
];

/// The key of a written shortcut (an upper-case character or an aria name such as `ArrowLeft`) as a kebab key name.
fn kebab(key: &str) -> String {
    let lower = key.to_ascii_lowercase();
    if let Some((_, name)) = PUNCTUATION.iter().find(|(c, _)| *c == lower) {
        return (*name).to_owned();
    }
    let mut out = String::new();
    for (index, c) in key.chars().enumerate() {
        if c.is_ascii_uppercase()
            && index > 0
            && !key
                .chars()
                .nth(index - 1)
                .is_some_and(|p| p.is_ascii_digit())
            && key.len() > 2
        {
            out.push('-');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

/// The normal spelling of a written shortcut, or none when it is no shortcut. The grammar is read by `fs-core-format-shortcut` (the one
/// reader of the new line: `Primary`, `Control`/`Ctrl`, `Alt`, `Shift`, `Meta`, aria key names, `Primary++` for the plus key); this
/// function only spells the result as the key names of the engine contract (modifiers in the order `ctrl`, `alt`, `shift`, `meta`, then
/// the key, kebab, joined by `-`) with `Primary` resolved for `platform`. A modifier written after the key (`s+ctrl`) is refused by the reader itself.
#[must_use]
pub(crate) fn normalize(text: &str, platform: Platform) -> Option<String> {
    let shortcut = Shortcut::parse(text).ok()?;
    let held = shortcut.modifiers().resolved(platform);
    let mut out: Vec<String> = [
        (held.control, "ctrl"),
        (held.alt, "alt"),
        (held.shift, "shift"),
        (held.meta, "meta"),
    ]
    .iter()
    .filter(|(on, _)| *on)
    .map(|(_, name)| (*name).to_owned())
    .collect();
    out.push(kebab(shortcut.key()));
    Some(out.join("-"))
}

/// The key name of a gesture of the engine (already in the one spelling of the contract: modifiers in the order `ctrl`, `alt`, `shift`,
/// `meta`, then the key, kebab), trimmed and lower case; none when empty.
#[must_use]
pub(crate) fn gesture_name(name: &str) -> Option<String> {
    let name = name.trim().to_ascii_lowercase();
    (!name.is_empty()).then_some(name)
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
        super::standard::check_word(line)?;
        let selection = selection || super::menu::needs_selection(line.on.as_ref());
        if let Some(shortcut) = &line.shortcut {
            let bad = || refuse(ComposeCode::ShortcutBad, "key", shortcut.as_str());
            let key = normalize(shortcut.as_str(), settings.platform).ok_or_else(bad)?;
            // `Primary` is the platform's own modifier, not the OS key: the table of the door is asked with `Primary` as `ctrl`
            let written = normalize(shortcut.as_str(), Platform::Linux).ok_or_else(bad)?;
            // the exception of `Primary` lifts the rule of the reserved MODIFIER only; a chord of the table is always checked
            let primary = Shortcut::parse(shortcut.as_str()).is_ok_and(|s| s.modifiers().primary);
            if reserved(&written, settings)
                || chord_kept(&key, settings)
                || reserved(&key, settings) && !primary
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
                    shell: super::standard::shell_of(line),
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
/// `shortcut-bad`, `shortcut-reserved`, `shortcut-duplicate` and `shell-word-unknown` (see [`ComposeCode`]).
pub(crate) fn shortcut_table(
    description: &Description,
    settings: &ComposeSettings,
) -> Result<HashMap<String, Route>, ComposeRefusal> {
    let mut table = HashMap::new();
    let mut seen = HashSet::new();
    walk(
        &super::standard::expanded(&description.menu),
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
    use fs_core_format_shortcut::Platform;

    fn normalize(text: &str) -> Option<String> {
        normalize_with(text, Platform::Linux)
    }

    #[test]
    fn one_spelling_for_a_combination() {
        assert_eq!(normalize("Ctrl+S").as_deref(), Some("ctrl-s"));
        assert_eq!(normalize("shift+ctrl+s").as_deref(), Some("ctrl-shift-s"));
        assert_eq!(
            normalize("Meta+Alt+Control+X").as_deref(),
            Some("ctrl-alt-meta-x")
        );
        assert_eq!(normalize("PageDown").as_deref(), Some("page-down"));
        assert_eq!(normalize("f2").as_deref(), Some("f2"));
        assert_eq!(normalize("ctrl+"), None);
        assert_eq!(normalize(""), None);
        assert_eq!(normalize("ctrl+shift"), None);
        assert_eq!(
            normalize("s+ctrl"),
            None,
            "a modifier after the key is no combination"
        );
        // the grammar of the description format (read by fs-core-format-shortcut): Primary, aria names, punctuation
        assert_eq!(
            normalize("Primary+Shift+Z").as_deref(),
            Some("ctrl-shift-z")
        );
        assert_eq!(
            normalize_with("Primary+Q", Platform::Mac).as_deref(),
            Some("meta-q")
        );
        assert_eq!(normalize("Primary+,").as_deref(), Some("ctrl-comma"));
        assert_eq!(normalize("Primary++").as_deref(), Some("ctrl-plus"));
        assert_eq!(normalize("F1").as_deref(), Some("f1"));
        assert_eq!(normalize("Escape").as_deref(), Some("escape"));
        assert_eq!(normalize("ArrowLeft").as_deref(), Some("arrow-left"));
        assert_eq!(normalize("Primary+Enter").as_deref(), Some("ctrl-enter"));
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
