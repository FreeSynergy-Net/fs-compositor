//! The typed names of a description, each parsed once at the edge: the element id, the plain name, the command name, the scope token and the
//! bounded text. The block and slot names are the names of the engine contract crate. No bare string travels in the model.
//!
//! Pattern: Value object (parse, don't validate).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::BTreeSet;

use fs_core_engine_contract::BlockName;

use super::code::DescriptionRefusal;

/// The longest element id in bytes.
pub const ELEMENT_ID_MAX: usize = 128;
/// The longest plain name or command name in bytes.
pub const NAME_MAX: usize = 64;
/// The longest scope token in bytes (OAuth 2.0 scope-token grammar, RFC 6749 section 3.3).
pub const SCOPE_TOKEN_MAX: usize = 256;
/// The longest bounded text in bytes.
pub const TEXT_MAX: usize = 4096;

macro_rules! checked_text {
    ($(#[$doc:meta])* $name:ident, $max:expr, $fits:expr) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(String);

        impl $name {
            /// Parses the text; `None` when it does not fit the grammar.
            #[must_use]
            pub fn parse(text: &str) -> Option<Self> {
                let fits: fn(&str) -> bool = $fits;
                (text.len() <= $max && fits(text)).then(|| Self(text.to_owned()))
            }

            /// The text.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }
    };
}

fn kebab(text: &str) -> bool {
    let bytes = text.as_bytes();
    !text.is_empty()
        && bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
        && !text.starts_with('-')
        && !text.ends_with('-')
        && !text.contains("--")
}

checked_text!(
    /// The id of a node (`elem`): starts with a lower-case letter or digit, then lower-case letters, digits and `: / . _ -`.
    ElementId,
    ELEMENT_ID_MAX,
    |t| {
        t.bytes()
            .next()
            .is_some_and(|first| first.is_ascii_lowercase() || first.is_ascii_digit())
            && t.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b":/._-".contains(&b))
    }
);
checked_text!(
    /// A plain name: lower-case ASCII letters, digits and single `-` (a page, a view, a place, a text key, a language).
    Name,
    NAME_MAX,
    kebab
);
checked_text!(
    /// The name of a command of a module: kebab segments joined by `.` (`capture.shot`).
    CommandName,
    NAME_MAX,
    |t| t.split('.').all(|s| !s.is_empty() && kebab(s))
);
checked_text!(
    /// The scope word of a source: one OAuth 2.0 `scope-token`. What it means belongs to the module that serves the source.
    ScopeToken,
    SCOPE_TOKEN_MAX,
    |t| !t.is_empty()
        && t.bytes()
            .all(|b| b == 0x21 || (0x23..=0x5B).contains(&b) || (0x5D..=0x7E).contains(&b))
);
checked_text!(
    /// The name of a field of a record (`due`, `recurrenceRule`): letters, digits and `-`, segments joined by `.`.
    FieldName,
    NAME_MAX,
    |t| t
        .split('.')
        .all(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
);
checked_text!(
    /// A bounded text without control characters; it may be empty (a contract range, a type name, a shortcut, a setting value, a message).
    Text,
    TEXT_MAX,
    |t| !t.chars().any(|c| c.is_control() && c != '\n')
);

/// The block names the catalog knows: an INPUT of the reader, never a dependency on a component crate.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KnownBlocks(BTreeSet<BlockName>);

impl KnownBlocks {
    /// Builds the list from names.
    ///
    /// # Errors
    /// `name-bad` (with `what` = `block`) for the first name that is not a block name.
    pub fn from_names<'a>(
        names: impl IntoIterator<Item = &'a str>,
    ) -> Result<Self, DescriptionRefusal> {
        let mut set = BTreeSet::new();
        for name in names {
            let parsed = BlockName::parse(name).map_err(|_| {
                super::code::refuse_at(super::DescriptionCode::NameBad, "known-blocks")
                    .with_text("what", "block")
            })?;
            set.insert(parsed);
        }
        Ok(Self(set))
    }

    /// Does the list hold the block?
    #[must_use]
    pub fn contains(&self, block: &BlockName) -> bool {
        self.0.contains(block)
    }
}
