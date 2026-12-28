//! The port itself: [`ModuleLink`] (which modules, and a connection) and [`ModuleRead`] (what a feed does with a connection).
//!
//! Pattern: Port (a trait with data-only types). No word writes or invokes; the border and the loader are behind it.
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::admitted::Admitted;
use crate::caller::Caller;
use crate::data::{FormData, Wanted};
use crate::limits::Limits;
use crate::module_name::ModuleName;
use crate::refusal::{SourcesCode, SourcesRefusal, refuse};
use crate::window_id::WindowId;
use fs_core_value::Reference;

/// Port: the display's view of the module connection. The border decides who may connect; the display only receives the answer.
pub trait ModuleLink {
    /// The modules `window` may connect to for `caller`, each with what the window needs from it. The list is computed for that caller (the
    /// subject and the actor of the CURRENT word) and for no other; a module the caller may not read is neither listed here nor connectable.
    fn admitted(&self, window: &WindowId, caller: &Caller) -> Vec<Admitted>;

    /// Makes sure the one service of `module` runs (version handshake, cold-start wait) and answers a read connection BOUND to `window` and
    /// `caller`: the starter and an AI on one window have different connections, each with its own admission.
    ///
    /// # Errors
    /// `unreachable`, `not-admitted`, `version-too-old`, `version-too-new`.
    fn connect(
        &self,
        window: &WindowId,
        caller: &Caller,
        module: &ModuleName,
        limits: &Limits,
    ) -> Result<Box<dyn ModuleRead>, SourcesRefusal>;
}

/// Port: a read connection to one module for one window. It reads forms and keeps the heartbeat; it has no word that writes.
pub trait ModuleRead {
    /// The window this connection was made for.
    fn window(&self) -> &WindowId;

    /// The caller this connection was made for.
    fn caller(&self) -> &Caller;

    /// The negotiated `FormSource` level.
    fn level(&self) -> u32;

    /// The pages of `forms` for the window of this connection. An implementer only reads: it never sees a window to compare. The
    /// window binding lives in ONE place, [`read_forms`], which is the only way a feed reads; a feed never calls this word directly.
    ///
    /// # Errors
    /// `connection-closed`, `form-unknown`, `unreachable`.
    fn read_bound(&self, forms: &[Reference]) -> Result<Vec<FormData>, SourcesRefusal>;

    /// The heartbeat the part keeps while the window is open; a connection without a beat is dropped after `Limits::idle_drop`.
    ///
    /// # Errors
    /// `connection-closed`, `unreachable`.
    fn beat(&self) -> Result<(), SourcesRefusal>;
}

/// The ONE entry through which a feed reads. It compares the window of `wanted` with the window the connection was made for and
/// refuses `window-mismatch` (parameters `wanted` and `bound`, the UUIDs of the two windows), then compares the caller and refuses
/// `caller-mismatch`, both BEFORE [`ModuleRead::read_bound`] is called, so no implementer can forget the check (row M1).
///
/// # Errors
/// `window-mismatch`, `caller-mismatch`, and what [`ModuleRead::read_bound`] refuses.
pub fn read_forms(
    connection: &dyn ModuleRead,
    wanted: &Wanted,
) -> Result<Vec<FormData>, SourcesRefusal> {
    if wanted.window() != connection.window() {
        return Err(refuse(SourcesCode::WindowMismatch)
            .with_text("wanted", wanted.window().0.to_string())
            .with_text("bound", connection.window().0.to_string()));
    }
    if wanted.caller() != connection.caller() {
        return Err(refuse(SourcesCode::CallerMismatch));
    }
    connection.read_bound(wanted.forms())
}
