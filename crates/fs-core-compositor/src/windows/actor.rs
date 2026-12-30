//! The actor of a delegated stamp: who acts for the subject (the person). The rights of a window are the INTERSECTION of the subject
//! and the actor, so the door judges both. These types are a small typed PLACEHOLDER until the real verified stamp type of the
//! connector exists; they carry no right themselves.
//!
//! Pattern: Value object (a closed kind and an opaque, parsed name).
//!
//! Written with AI help (Claude Sonnet 5.5).

/// The longest actor name in bytes.
pub const ACTOR_NAME_MAX: usize = 64;

/// What kind of actor acts for the subject. An AI actor makes every window it runs carry the AI mark.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ActorKind {
    /// The starter of a program: a program the person runs.
    Starter,
    /// An AI seat acting for the person.
    Ai,
}

/// The opaque name of an actor (such as `starter` or the name of an AI seat): lower-case ASCII letters, digits and single `-`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ActorName(String);

impl ActorName {
    /// Parses a name; `None` when it is empty, longer than [`ACTOR_NAME_MAX`] or not lower-case kebab.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let chars_ok = text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        let shape_ok = !text.is_empty()
            && text.len() <= ACTOR_NAME_MAX
            && chars_ok
            && !text.starts_with('-')
            && !text.ends_with('-')
            && !text.contains("--");
        shape_ok.then(|| Self(text.to_owned()))
    }

    /// The name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The actor of a stamp: its kind and its name.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Actor {
    kind: ActorKind,
    name: ActorName,
}

impl Actor {
    /// An actor of `kind` named `name`.
    #[must_use]
    pub fn new(kind: ActorKind, name: ActorName) -> Self {
        Self { kind, name }
    }

    /// The ordinary starter (named `starter`).
    ///
    /// # Panics
    /// Never: `starter` is a valid name.
    #[must_use]
    pub fn starter() -> Self {
        Self::new(
            ActorKind::Starter,
            ActorName::parse("starter").expect("a valid name"),
        )
    }

    /// The kind of the actor.
    #[must_use]
    pub fn kind(&self) -> ActorKind {
        self.kind
    }

    /// The name of the actor.
    #[must_use]
    pub fn name(&self) -> &ActorName {
        &self.name
    }
}
