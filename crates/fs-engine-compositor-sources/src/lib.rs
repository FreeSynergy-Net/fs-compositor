//! `fs-engine-compositor-sources`: the port between the window feeds of the display and the module connection. The display asks "which modules
//! may this window read" ([`ModuleLink::admitted`]) and "give me a read connection to this module" ([`ModuleLink::connect`]); the
//! border (the module loader and the door) answers. The port is data and coded refusals only: no fs-rpc, no socket, no process, no
//! registry word in its signature or in its dependencies (graph row `tests/crate_graph.rs`).
//!
//! The port has NO word that writes and none that invokes: writes go through the workflow bus. A connection is bound to
//! the window AND the caller (subject and actor of the word) it was made for (row M1): [`read_forms`], the one entry of a feed, refuses a
//! request that names another window with `window-mismatch` and another caller with `caller-mismatch` before the connection is asked.
//!
//! Pattern: Port (a trait with data-only types); the starter implements it now, the module host later, and the display does not change.
//!
//! Written with AI help (Claude Sonnet 5.5).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod admitted;
mod caller;
mod data;
mod limits;
mod link;
mod module_name;
mod refusal;
mod window_id;

pub use admitted::{Admitted, Need};
pub use caller::{Actor, Caller, Subject};
pub use data::{FormData, Wanted};
pub use limits::{
    IDLE_DROP_CODE_CEILING, Limits, MAX_PAGE_BYTES_CODE_CEILING, MAX_PAGES_CODE_CEILING,
};
pub use link::{ModuleLink, ModuleRead, read_forms};
pub use module_name::{MODULE_NAME_MAX, ModuleName};
pub use refusal::{SourcesCode, SourcesRefusal, refuse};
pub use window_id::WindowId;
