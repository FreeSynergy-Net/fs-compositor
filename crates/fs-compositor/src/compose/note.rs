//! The notes of a compose: facts the compose result carries next to the scene when it had to leave something out, never a refusal and
//! never a log line. The host may show them or ignore them; the scene is complete in the sense that it can be drawn.
//!
//! Pattern: Value object (a closed code plus the element it names).
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::description::ElementId;

/// What a note says.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteCode {
    /// A top-level menu entry had no room left in the menu bar and is not drawn.
    MenuBarOverflow,
}

impl NoteCode {
    /// The stable word of the code.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::MenuBarOverflow => "menu-bar-overflow",
        }
    }
}

/// One note: the code and the element of the description it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComposeNote {
    code: NoteCode,
    element: ElementId,
}

impl ComposeNote {
    /// A note of `code` about `element`.
    #[must_use]
    pub fn new(code: NoteCode, element: ElementId) -> Self {
        Self { code, element }
    }

    /// What the note says.
    #[must_use]
    pub fn code(&self) -> NoteCode {
        self.code
    }

    /// The element it names.
    #[must_use]
    pub fn element(&self) -> &ElementId {
        &self.element
    }
}
