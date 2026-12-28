//! The refusals of compose: stable codes with typed parameters, never a sentence. The program words them under the key
//! `core-compositor-compose-error-<code>`.
//!
//! Pattern: Value object + catalog (`ErrorCode` of fs-core-code).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_code::{Coded, ErrorCode};

/// The stable codes of compose. Variants are never renamed or reused.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComposeCode {
    /// `{page}`: the description has no page with this number.
    PageUnknown,
    /// `{block}`: the description names a block of the trusted layer; only compose draws those.
    TrustedBlockName,
    /// `{block}`: the engine cannot draw this block (it is not in its capabilities).
    BlockUnsupported,
    /// `{form}`: a page of records is not valid (not text, not the records shape, a value of another type, too many records).
    RecordsBad,
    /// `{what}`: the window is too small for the frame, or a size does not fit a geometry.
    SizeBad,
    /// `{what}`: a name or a displayed text does not fit its grammar or its bound.
    TextBad,
    /// `{code}`: the scene failed its own check (`Scene::check`).
    SceneBad,
    /// `{depth}`: the menu has lines nested deeper than the compose setting `menu_depth`.
    MenuTooDeep,
    /// `{key}`: two menu lines have the same shortcut.
    ShortcutDuplicate,
    /// `{key}`: a shortcut names a key the trusted layer keeps (the setting `reserved_keys`).
    ShortcutReserved,
    /// `{key}`: a shortcut is not a key combination (empty, or a modifier without a key).
    ShortcutBad,
    /// `{word}`: a menu line of the description names a word of the shell (`app.*`) that the table of the crate does not declare.
    ShellWordUnknown,
    /// `{element}`: a top-level menu entry does not fit in the width of the menu bar (the first one that does not).
    MenuBarOverflow,
}

impl ErrorCode for ComposeCode {
    const PREFIX: &'static str = "core-compositor-compose-error-";
    const ALL: &'static [Self] = &[
        Self::PageUnknown,
        Self::TrustedBlockName,
        Self::BlockUnsupported,
        Self::RecordsBad,
        Self::SizeBad,
        Self::TextBad,
        Self::SceneBad,
        Self::MenuTooDeep,
        Self::ShortcutDuplicate,
        Self::ShortcutReserved,
        Self::ShortcutBad,
        Self::ShellWordUnknown,
        Self::MenuBarOverflow,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::PageUnknown => "page-unknown",
            Self::TrustedBlockName => "trusted-block-name",
            Self::BlockUnsupported => "block-unsupported",
            Self::RecordsBad => "records-bad",
            Self::SizeBad => "size-bad",
            Self::TextBad => "text-bad",
            Self::SceneBad => "scene-bad",
            Self::MenuTooDeep => "menu-too-deep",
            Self::ShortcutDuplicate => "shortcut-duplicate",
            Self::ShortcutReserved => "shortcut-reserved",
            Self::ShortcutBad => "shortcut-bad",
            Self::ShellWordUnknown => "shell-word-unknown",
            Self::MenuBarOverflow => "menu-bar-overflow",
        }
    }
}

/// A refusal of compose: a code with typed parameters.
pub type ComposeRefusal = Coded<ComposeCode>;

/// A refusal of compose with one text parameter.
pub(crate) fn refuse(code: ComposeCode, key: &str, value: &str) -> ComposeRefusal {
    Coded::new(code).with_text(key, value)
}
