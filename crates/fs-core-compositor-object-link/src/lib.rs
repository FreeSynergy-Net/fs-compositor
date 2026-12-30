//! `fs-core-compositor-object-link`: the sources port of the display over the object host. The records of the forms of a module are read
//! through the door-verified call of the window's person (the host applies sight, the AI ceiling and record visibility as for any
//! client), read only, with the bounds of the port: at most `max_pages` pages of at most `max_page_bytes`; a read that hits a bound is cut
//! and its last page says `partial = true`.
//!
//! The door's proof and the object host stay behind two small ports ([`Doorway`], [`ObjectReads`]); the proof type is the door's own, this
//! crate never builds or inspects one. The service-module link (module words over a local connection) is a second implementation of the
//! same port, not a second port.
//!
//! Pattern: Adapter (the sources port on the object host).
//!
//! Written with AI help (Claude Sonnet 5.5).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod config;
mod connection;
mod link;
mod pages;
mod ports;

pub use config::{FormKind, ModuleSpec, ObjectLinkConfig, ROWS_PER_PAGE_MOST};
pub use connection::ObjectConnection;
pub use link::ObjectLink;
pub use ports::{Doorway, ObjectPage, ObjectReads, ObjectRefusal, ObjectRow, PageCursor};
