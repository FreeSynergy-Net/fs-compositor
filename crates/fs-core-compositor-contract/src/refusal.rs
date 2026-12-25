//! The refusals of the contract: stable codes with typed parameters, never a sentence (ADR 0057). The program words them under the
//! key `core-compositor-contract-error-<code>`.
//!
//! Pattern: Value object + catalog (`ErrorCode` of fs-core-code).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_code::{Coded, ErrorCode};

/// The stable codes of the engine contract. Variants are never renamed or reused.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineCode {
    /// The stamp is the plain stamp of the starter, not a delegated one that names the person: no window opens for a person with it.
    DelegationRequired,
    /// `{actor}`: the actor of the stamp is not the actor of the request or of the window.
    ActorMismatch,
    /// `{window}`: no such open window FOR THIS SUBJECT. Another subject's window answers the same, so its existence does not leak.
    WindowUnknown,
    /// `{frontend}`: the description of the frontend is not known to the engine.
    FrontendUnknown,
    /// `{target}`: no frontend can show the target.
    TargetUnknown,
    /// `{width, height, ceiling}`: a side is above the ceiling.
    SizeTooLarge,
    /// A side of a size is 0.
    SizeEmpty,
    /// `{side}`: the ceiling is 0 or above the ceiling of the code.
    SizeCeilingBad,
    /// `{since, oldest}`: the cursor is older than the ring of the subject keeps; events were dropped and are never silently lost.
    EventGap,
    /// `{since, newest}`: the cursor is from the future, so it is not one this engine gave.
    EventCursorBad,
    /// `{window}`: the saved state cannot be restored (the door refused the actor for it now).
    RestoreRefused,
    /// A write of a sample window cannot be routed to the sample layer.
    SampleUnroutable,
    /// The engine is not ready (still starting or already stopping).
    NotReady,
    /// `{limit}`: the subject already has the most open windows the engine allows; close one first.
    TooManyWindows,
    /// `{reason}`: the window could not be composed or drawn (the reason is the code of the compose or scene refusal, such as `block-unsupported`).
    ComposeFailed,
}

impl ErrorCode for EngineCode {
    const PREFIX: &'static str = "core-compositor-contract-error-";
    const ALL: &'static [Self] = &[
        Self::DelegationRequired,
        Self::ActorMismatch,
        Self::WindowUnknown,
        Self::FrontendUnknown,
        Self::TargetUnknown,
        Self::SizeTooLarge,
        Self::SizeEmpty,
        Self::SizeCeilingBad,
        Self::EventGap,
        Self::EventCursorBad,
        Self::RestoreRefused,
        Self::SampleUnroutable,
        Self::NotReady,
        Self::TooManyWindows,
        Self::ComposeFailed,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::DelegationRequired => "delegation-required",
            Self::ActorMismatch => "actor-mismatch",
            Self::WindowUnknown => "window-unknown",
            Self::FrontendUnknown => "frontend-unknown",
            Self::TargetUnknown => "target-unknown",
            Self::SizeTooLarge => "size-too-large",
            Self::SizeEmpty => "size-empty",
            Self::SizeCeilingBad => "size-ceiling-bad",
            Self::EventGap => "event-gap",
            Self::EventCursorBad => "event-cursor-bad",
            Self::RestoreRefused => "restore-refused",
            Self::SampleUnroutable => "sample-unroutable",
            Self::NotReady => "not-ready",
            Self::TooManyWindows => "too-many-windows",
            Self::ComposeFailed => "compose-failed",
        }
    }
}

/// A refusal of the engine: a code with typed parameters.
pub type EngineRefusal = Coded<EngineCode>;

/// A refusal without parameters.
#[must_use]
pub fn refuse(code: EngineCode) -> EngineRefusal {
    Coded::new(code)
}
