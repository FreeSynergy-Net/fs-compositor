//! The refusals of the port: stable codes with typed parameters, never a sentence (ADR 0057). The program words them under the key
//! `core-compositor-sources-error-<code>`.
//!
//! Pattern: Value object + catalog (`ErrorCode` of fs-core-code).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_code::{Coded, ErrorCode};

/// The stable codes of the sources port. Variants are never renamed or reused.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourcesCode {
    /// `{module}`: the module cannot be reached (not running, not startable, no answer in time).
    Unreachable,
    /// `{module}`: the window may not connect to this module (the border did not admit it).
    NotAdmitted,
    /// `{module, wanted, offered}`: the module speaks another version than the display needs.
    VersionTooOld,
    /// `{module, wanted, offered}`: the display speaks an older version than the module needs.
    VersionTooNew,
    /// `{wanted, bound}`: the UUIDs of the window of the request and of the window the connection is bound to; a connection made for one
    /// window was asked to read for another.
    WindowMismatch,
    /// No parameters: a connection made for one caller (subject and actor of a word) was asked to read for another caller. The caller is not
    /// named in the refusal.
    CallerMismatch,
    /// `{module}`: the connection is closed (dropped as idle or ended by the module).
    ConnectionClosed,
    /// `{field, value, ceiling}`: a bound of the limits is 0 or above its code ceiling (`ceiling` is the code ceiling of that field).
    LimitsBad,
    /// The text is not a module name.
    ModuleNameBad,
    /// `{form}`: a wanted form is not declared by the module.
    FormUnknown,
}

impl ErrorCode for SourcesCode {
    const PREFIX: &'static str = "core-compositor-sources-error-";
    const ALL: &'static [Self] = &[
        Self::Unreachable,
        Self::NotAdmitted,
        Self::VersionTooOld,
        Self::VersionTooNew,
        Self::WindowMismatch,
        Self::CallerMismatch,
        Self::ConnectionClosed,
        Self::LimitsBad,
        Self::ModuleNameBad,
        Self::FormUnknown,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::Unreachable => "unreachable",
            Self::NotAdmitted => "not-admitted",
            Self::VersionTooOld => "version-too-old",
            Self::VersionTooNew => "version-too-new",
            Self::WindowMismatch => "window-mismatch",
            Self::CallerMismatch => "caller-mismatch",
            Self::ConnectionClosed => "connection-closed",
            Self::LimitsBad => "limits-bad",
            Self::ModuleNameBad => "module-name-bad",
            Self::FormUnknown => "form-unknown",
        }
    }
}

/// A refusal of the port: a code with typed parameters.
pub type SourcesRefusal = Coded<SourcesCode>;

/// A refusal without parameters.
#[must_use]
pub fn refuse(code: SourcesCode) -> SourcesRefusal {
    Coded::new(code)
}
