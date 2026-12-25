//! Who asks: the caller of one word of a window, the subject and the actor of the stamp of that word.
//!
//! Pattern: Value object (opaque newtypes; they carry no right, the border judges them).
//!
//! Written with AI help (Claude Sonnet 5.5).

/// The subject of a window: the person it belongs to, as the door names them (opaque here). It is the same for every word of a window.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Subject(pub String);

/// The actor of one word: who acts for the subject (a starter or an AI seat), as the door names it (opaque here). It CHANGES from word
/// to word inside one window.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Actor(pub String);

/// The caller of the current word of a window. A connection is made for one window AND one caller; the border admits modules per
/// caller, so an AI word never reads with the admission of the starter.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Caller {
    /// The person the window belongs to.
    pub subject: Subject,
    /// Who acts for the person in this word.
    pub actor: Actor,
}
