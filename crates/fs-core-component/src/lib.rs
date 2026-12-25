//! `fs-core-component`: the engine-free description of the building blocks a frontend names. A block is a typed name plus its slots (what
//! it takes), parts, states and variants, as DATA read from the contract file; nothing here draws. A drawer per engine lives in its own
//! crate and is found by the block name.
//!
//! First light: `empty-state`, `form-field`, `select`, `table`, `detail-page` and `grid`.
//!
//! Pattern: none — this file only declares modules and re-exports the public API.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
#![allow(clippy::must_use_candidate, clippy::module_name_repetitions)]

mod block;
mod catalog;
pub mod empty_state;
mod name;

pub use block::{Block, Slot};
pub use catalog::{Catalog, CatalogProblem, FIRST_LIGHT};
pub use name::{BlockName, NameProblem};
