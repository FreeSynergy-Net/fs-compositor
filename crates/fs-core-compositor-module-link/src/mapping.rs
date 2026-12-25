//! The refusals of the module host mapped onto the codes of the port.
//!
//! Pattern: Mapper (one function, one table; a code is chosen here and nowhere else).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_sources::{ModuleName, SourcesCode, SourcesRefusal, refuse};
use fs_core_module::run::EnsureError;

fn with_module(code: SourcesCode, module: &ModuleName) -> SourcesRefusal {
    refuse(code).with_text("module", module.as_str())
}

/// The refusal of the port for a refusal of `ensure_running`.
///
/// 1. not installed -> `not-admitted` (a module that is not listed is not connectable, and the window learns nothing about what is installed);
/// 2. no stamp, refused by the module -> `not-admitted` (the door said no);
/// 3. a level too old or too new -> `version-too-old` / `version-too-new` with `wanted` and `offered`;
/// 4. everything else (unreachable, service changed, bad answer, a cause this crate does not know yet) -> `unreachable`.
pub(crate) fn from_ensure(error: EnsureError, module: &ModuleName) -> SourcesRefusal {
    match error {
        EnsureError::NotInstalled | EnsureError::NoStamp | EnsureError::Refused => {
            with_module(SourcesCode::NotAdmitted, module)
        }
        EnsureError::VersionTooOld { said, minimum } => {
            with_module(SourcesCode::VersionTooOld, module)
                .with_number("wanted", u64::from(minimum))
                .with_number("offered", u64::from(said))
        }
        EnsureError::VersionTooNew { said, maximum } => {
            with_module(SourcesCode::VersionTooNew, module)
                .with_number("wanted", u64::from(maximum))
                .with_number("offered", u64::from(said))
        }
        _ => with_module(SourcesCode::Unreachable, module),
    }
}
