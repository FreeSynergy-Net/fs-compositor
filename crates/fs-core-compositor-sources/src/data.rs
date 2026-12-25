//! What a feed asks and what it gets: the wanted forms of one window and the pages of each declared form. Read only.
//!
//! Pattern: Value object.
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::caller::Caller;
use crate::window_id::WindowId;
use fs_core_value::Reference;

/// A read of the forms of ONE window for ONE caller. It names both, so a connection can check that it reads for the window and the caller it
/// was made for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wanted {
    window: WindowId,
    caller: Caller,
    forms: Vec<Reference>,
}

impl Wanted {
    /// A read for `window` by `caller` of `forms` (the forms the module declares; an empty list asks for none).
    #[must_use]
    pub fn new(window: WindowId, caller: Caller, forms: Vec<Reference>) -> Self {
        Self {
            window,
            caller,
            forms,
        }
    }

    /// The caller the read is for.
    #[must_use]
    pub fn caller(&self) -> &Caller {
        &self.caller
    }

    /// The window the read is for.
    #[must_use]
    pub fn window(&self) -> &WindowId {
        &self.window
    }

    /// The wanted forms.
    #[must_use]
    pub fn forms(&self) -> &[Reference] {
        &self.forms
    }
}

/// The pages of one declared form, already cleaned and bounded by the module client (a feed never sees a raw foreign answer).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormData {
    /// The form the pages belong to.
    pub form: Reference,
    /// The pages in order; each page is one bounded answer of the module.
    pub pages: Vec<Vec<u8>>,
}
