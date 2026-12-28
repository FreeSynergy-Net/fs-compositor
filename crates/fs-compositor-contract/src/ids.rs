//! The typed, opaque ids of the contract. None of them is a bare string; each wraps a value type of `fs-core-value`.
//!
//! Pattern: Value object (newtype per meaning, parse once at the edge).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_value::{ObjectId, PersonRef, Reference};

/// The description of a frontend by key and version, as a reference.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FrontendRef(pub Reference);

/// The person (or the seat) that acts in a window. It is never an identity of the engine.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ActorRef(pub PersonRef);

/// One open window of an engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WindowRef(pub ObjectId);

/// The look (theme and style layers) a picture is drawn with.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LookRef(pub Reference);

/// The scope of a window (the kind and record it shows), as a reference.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ScopeRef(pub Reference);

/// A form and, optionally, a record to SHOW when a window starts (the first-start "me" form). It is not an act and not a permission:
/// the door still checks what the actor may see.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct StartView {
    /// The form to show.
    pub form: Reference,
    /// The record to show in it; `None` = the form without a record.
    pub record: Option<ObjectId>,
}

/// A typed link target: what `[text](target)` hands over when it wants a window.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Target {
    /// The kind of the record the link points at.
    pub kind: Reference,
    /// The record itself; `None` = the kind as a whole.
    pub record: Option<ObjectId>,
    /// The frontend that shows it; `None` = the engine picks the one of the kind.
    pub frontend: Option<FrontendRef>,
    /// The word of a program the link names; `None` = none.
    pub program: Option<Reference>,
}

impl Target {
    /// A target that names only the kind.
    #[must_use]
    pub fn of_kind(kind: Reference) -> Self {
        Self {
            kind,
            record: None,
            frontend: None,
            program: None,
        }
    }
}
