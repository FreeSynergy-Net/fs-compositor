//! `fs-core-compositor-module-link`: the adapter that implements the sources port ([`fs_core_compositor_sources::ModuleLink`]) on the
//! module host. It keeps the connector and module host dependencies out of the display and out of the port crate.
//!
//! What it does: [`ModuleHostLink::admitted`] lists the installed modules the door admits for the subject and actor of a window;
//! [`ModuleHostLink::connect`] asks the door again, makes the service run through the module host (`ensure_running`) with a stamp
//! the [`Minter`] gives, and answers a read connection bound to the window; a connection without a beat is dropped after the idle time.
//!
//! The real door and the real window table are other crates: they come in through the ports [`Admission`], [`WindowOwner`] and
//! [`Minter`], and the clock through [`Clock`]. Nothing here decides a right.
//!
//! Pattern: Adapter (the port of the display on the module host), with the four ports of its border injected.
//!
//! Written with AI help (Claude Sonnet 5.5).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
#![cfg(unix)]

mod connection;
mod link;
mod mapping;
mod mint;
mod pages;
mod ports;

pub use fs_core_compositor_sources::{Actor, Caller, Subject};
pub use link::{HostSettings, LinkPorts, ModuleHostLink};
pub use ports::{
    Admission, AdmissionRefused, Clock, MintRefused, MintRequest, Minter, WindowOwner,
};
