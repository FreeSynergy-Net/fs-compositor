//! The window a read is made for.
//!
//! Pattern: Value object (newtype, opaque).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_value::ObjectId;

/// One open window of the display. The border computes `admitted` and `connect` for the actor of this window; the id carries no right.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WindowId(pub ObjectId);
