//! The two ports of this crate: the door's proof for one window and the read of one page of records of a kind.
//!
//! Pattern: Port (traits with data-only types). The proof type is the door's own (`Verified` of the door client in the real wiring); this
//! crate never builds one and never looks inside it.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_sources::{Caller, SourcesRefusal, WindowId};

/// The door side: makes the proof that this window's person acts, for the current word. A proof is for ONE window and ONE caller and is
/// short-lived: it is asked for again at every read and never kept.
pub trait Doorway {
    /// The door's proof (in the real wiring the verified call of the door client).
    type Proof;

    /// The proof for `caller` in `window`.
    ///
    /// # Errors
    /// `not-admitted` when the door does not verify the caller for this window, `unreachable` when the door cannot be asked.
    fn verified(&self, window: &WindowId, caller: &Caller) -> Result<Self::Proof, SourcesRefusal>;
}

/// Where a next page of a kind starts: opaque for this crate, handed back to the same host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageCursor(pub String);

/// One record of a page: its id as the text of a reference, and its fields as name and text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjectRow {
    /// The reference of the record (`urn:uuid:...`).
    pub id: String,
    /// The fields in order: name and text.
    pub values: Vec<(String, String)>,
}

/// One page of the live records of a kind that the person of the proof may see.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjectPage {
    /// The records.
    pub rows: Vec<ObjectRow>,
    /// Where the next page starts; `None` is the end.
    pub next: Option<PageCursor>,
}

/// Why the object host gave no page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ObjectRefusal {
    /// The host does not know the kind.
    KindUnknown,
    /// The proof is not fit for this read (the host refuses what the person may not read).
    NotAllowed,
    /// The host cannot be reached now (not running, no answer, or called from a place where it must not wait).
    Unreachable,
}

/// The host side, synchronous: one page of the records of `kind` for the person of `proof`, at most `limit` rows, after `after`. A real
/// implementation never blocks on the thread of a runtime it is called from: it refuses with `Unreachable` instead of hanging.
pub trait ObjectReads {
    /// The door's proof, the same type as the [`Doorway`] makes.
    type Proof;

    /// One page.
    ///
    /// # Errors
    /// [`ObjectRefusal`].
    fn list_page(
        &self,
        kind: &str,
        proof: &Self::Proof,
        after: Option<&PageCursor>,
        limit: usize,
    ) -> Result<ObjectPage, ObjectRefusal>;
}
