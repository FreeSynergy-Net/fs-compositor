//! What the starter hands in as data: the modules the display may read and, for each, which form is the list of which kind.
//!
//! Pattern: Value object (data from the installed, verified package; nothing here is read from a record).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_sources::{ModuleName, Need};
use fs_core_value::Reference;

/// One form of a module and the kind whose records it shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormKind {
    /// The form reference (`urn:fs:form:...`).
    pub form: Reference,
    /// The name of the kind on the object host.
    pub kind: String,
}

/// One module the display may read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleSpec {
    /// The module.
    pub module: ModuleName,
    /// What a window needs from it.
    pub need: Need,
    /// Its forms.
    pub forms: Vec<FormKind>,
}

/// The most rows one page may ask of the host: a bigger `rows_per_page` is refused when the link is made.
pub const ROWS_PER_PAGE_MOST: usize = 1000;

/// The most records one page of the host is asked for (`rows_per_page`) is a bound of the connection too: see `Limits` of the port for
/// pages and bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjectLinkConfig {
    /// The modules.
    pub modules: Vec<ModuleSpec>,
    /// Rows asked of the host per page; at least 1 and at most [`ROWS_PER_PAGE_MOST`].
    pub rows_per_page: usize,
}
