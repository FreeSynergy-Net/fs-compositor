//! The name of a module, parsed once at the edge.
//!
//! Pattern: Value object (parse, don't validate).
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::refusal::{SourcesCode, SourcesRefusal, refuse};

/// The longest module name in bytes.
pub const MODULE_NAME_MAX: usize = 64;

/// The name of a module, such as `fs-module-tasks`: lower-case ASCII letters, digits and single `-`, not empty, at most
/// [`MODULE_NAME_MAX`] bytes.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ModuleName(String);

impl ModuleName {
    /// Parses a name.
    ///
    /// # Errors
    /// `module-name-bad` when the text is empty, too long, or has a character other than `a-z`, `0-9`, `-`, starts or ends with `-`, or has `--`.
    pub fn parse(text: &str) -> Result<Self, SourcesRefusal> {
        let chars_ok = text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        if text.is_empty()
            || text.len() > MODULE_NAME_MAX
            || !chars_ok
            || text.starts_with('-')
            || text.ends_with('-')
            || text.contains("--")
        {
            return Err(refuse(SourcesCode::ModuleNameBad));
        }
        Ok(Self(text.to_owned()))
    }

    /// The name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
