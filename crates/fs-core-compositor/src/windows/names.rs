//! The names of the compositor's world: how a program's name and the name of one of its frontends are written as a reference to the
//! frontend description and as the link target that opens it. ONE place knows the scheme (a starter asks, it never writes a reference
//! itself); the scheme is data of this file, so a change of it is one edit here.
//!
//! Scheme: the frontend reference is `urn:fs:frontend:<program>.<frontend>:1`, the target names the program as `urn:fs:program:<program>:1`
//! (its kind is the program's own) and the frontend; no record (the kind as a whole).
//!
//! Pattern: Value factory (two pure functions on a plain type; the starter wraps them in its own port).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_contract::{FrontendRef, Target};
use fs_core_value::{CheckedName, ProgramName, Reference};

/// The version part of every reference of the scheme.
const VERSION: u32 = 1;

/// The names of the compositor's world. A plain type: it holds nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompositorNames;

impl CompositorNames {
    /// The reference to the frontend `frontend` (the word the program's description gives it) of the program `program`; none when the word
    /// is empty or has a character a reference cannot carry.
    #[must_use]
    pub fn frontend(&self, program: &ProgramName, frontend: &str) -> Option<FrontendRef> {
        if frontend.is_empty()
            || !frontend
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-')
        {
            return None;
        }
        Reference::parse(&format!(
            "urn:fs:frontend:{}.{frontend}:{VERSION}",
            program.as_str()
        ))
        .ok()
        .map(FrontendRef)
    }

    /// The link target that opens the frontend `frontend` of the program `program` in the compositor that already runs.
    #[must_use]
    pub fn target(&self, program: &ProgramName, frontend: &str) -> Option<Target> {
        let frontend_ref = self.frontend(program, frontend)?;
        let word =
            Reference::parse(&format!("urn:fs:program:{}:{VERSION}", program.as_str())).ok()?;
        Some(Target {
            kind: word.clone(),
            record: None,
            frontend: Some(frontend_ref),
            program: Some(word),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::CompositorNames;
    use fs_core_value::{CheckedName, ProgramName};

    #[test]
    fn a_program_and_its_frontend_have_one_reference_and_one_target() {
        let program = ProgramName::parse("tasks").unwrap();
        let names = CompositorNames;
        let frontend = names
            .frontend(&program, "table-record")
            .expect("a reference");
        assert_eq!(
            frontend.0.to_string(),
            "urn:fs:frontend:tasks.table-record:1"
        );
        let target = names.target(&program, "table-record").expect("a target");
        assert_eq!(target.frontend, Some(frontend));
        assert!(target.record.is_none(), "the kind as a whole");
    }

    #[test]
    fn a_word_a_reference_cannot_carry_has_no_name() {
        let program = ProgramName::parse("tasks").unwrap();
        for word in ["", "a b", "a:b", "ä"] {
            assert!(
                CompositorNames.frontend(&program, word).is_none(),
                "{word:?}"
            );
            assert!(CompositorNames.target(&program, word).is_none(), "{word:?}");
        }
    }
}
