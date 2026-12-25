//! The ports of the border the adapter does not own: who may connect (the door), whose window it is (the window table), the stamp of a
//! connection (the door's minter) and the clock.
//!
//! Pattern: Port (small traits, data-only arguments). The real door, the real window table and the real minter implement them later;
//! the tests of this crate use fakes.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::time::Duration;

use fs_core_compositor_sources::{Actor, ModuleName, Need, Subject, WindowId};
use fs_core_connector::Signed;

/// The door said no. It carries no reason: the window learns nothing about why.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdmissionRefused;

/// Port: the door's decision whether an actor may connect to a module for a subject, and what the window then needs from it.
pub trait Admission: Send + Sync {
    /// The need of the window when `actor` may read `module` for `subject`.
    ///
    /// # Errors
    /// [`AdmissionRefused`] when the door does not admit the module for this pair.
    fn may_connect(
        &self,
        subject: &Subject,
        actor: &Actor,
        module: &ModuleName,
    ) -> Result<Need, AdmissionRefused>;
}

/// Port: whose window it is. The window belongs to ONE subject for its whole life; the actor is not here: it comes with every word, in the
/// `Caller` of the port. The window table (the compositor) implements this.
pub trait WindowOwner: Send + Sync {
    /// The subject of `window`, or `None` when no such window is open (then nothing is admitted).
    fn subject_of(&self, window: &WindowId) -> Option<Subject>;
}

/// What a stamp is asked for: one connection to one module for one subject and actor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MintRequest {
    /// The subject the stamp speaks for.
    pub subject: Subject,
    /// The actor that acts for the subject.
    pub actor: Actor,
    /// The module the stamp is for (the audience).
    pub audience: ModuleName,
    /// The id of the connection the stamp is bound to (the module checks it against its own socket).
    pub connection: [u8; 16],
}

/// The minter gave no stamp.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MintRefused;

/// Port: the stamp of one call. The real one is the door's minter. It is asked for EVERY call (the hello and every page), never once per
/// connection, and it applies the door's admission of the subject, actor and audience of the request on every call: a revoked admission
/// stops reading at once (the next call is refused), not at the idle drop. A stamp is never kept or reused.
pub trait Minter: Send + Sync {
    /// A stamp for `request`.
    ///
    /// # Errors
    /// [`MintRefused`] when the door gives none.
    fn mint(&self, request: &MintRequest) -> Result<Signed, MintRefused>;
}

/// Port: a clock that only goes forward. The idle drop reads it; the adapter never reads the system clock.
pub trait Clock: Send + Sync {
    /// The time since an arbitrary start of this clock.
    fn now(&self) -> Duration;
}
