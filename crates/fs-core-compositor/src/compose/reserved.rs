//! The keys the trusted layer keeps: the ONE table of the door (`fs-core-door-keys`: the OS chords and the reserved modifiers), the keys that
//! move the focus and the keys the settings add. A menu shortcut that names one is refused at compose.
//!
//! Pattern: Pure functions over the table and the settings; no state.
//!
//! Written with AI help (Claude Sonnet 5.5).

use super::settings::ComposeSettings;

/// The keys that move the focus: the window's own, never a menu shortcut.
const FOCUS_KEYS: [&str; 2] = ["tab", "shift-tab"];

/// Whether a combination is one of the CHORDS kept: a chord of the door table or a key the settings add. A chord is kept on every platform,
/// also when it is written with `Primary` (the exception of `Primary` lifts the rule of the reserved modifier only).
pub(super) fn chord_kept(key: &str, settings: &ComposeSettings) -> bool {
    fs_core_door_keys::ReservedKeys::builtin()
        .chords()
        .iter()
        .any(|chord| chord == key)
        || settings.reserved_keys.iter().any(|extra| extra == key)
}

/// Whether a normalized combination is kept by the trusted layer: the ONE table of the door (`fs-core-door-keys`: the OS chords, every `meta`
/// combination, a key that is not in the one spelling), a key that moves the focus or a key the settings add. Settings only add, never remove.
pub(super) fn reserved(key: &str, settings: &ComposeSettings) -> bool {
    FOCUS_KEYS.contains(&key)
        || chord_kept(key, settings)
        || fs_core_door_keys::ReservedKeys::builtin().is_reserved(key)
}
