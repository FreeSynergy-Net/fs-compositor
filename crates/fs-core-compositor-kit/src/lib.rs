//! The fakes of the compositor contracts: a scripted engine (behind `Engine`), the ports of the window table (description source, door, clock, renderer) and a scripted module link (behind `ModuleLink`),
//! for tests. The draw-side fakes live in `fs-core-engine-kit`. A product crate lists this crate only under `[dev-dependencies]`; it is never part of a shipped host.
//!
//! Pattern: Fake (a scripted answer behind a port).
//!
//! Written with AI help (Claude Sonnet 5.5).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

pub mod fake_engine;
pub mod fake_engine_ports;
pub mod fake_ports;
pub mod fake_sources;
pub mod fake_time;
pub mod fake_view;
pub mod fake_views;

pub use fake_engine::{FakeEngine, FakeView};
pub use fake_engine_ports::{DrawLog, FakeActionSink, HandedOff, RecordingDraw};
pub use fake_ports::{FakeDescriptionSource, FakeDoor};
pub use fake_sources::{FakeModuleLink, FakeModuleRead, SharedLink};
pub use fake_time::{FakeClock, FakeNonceSource};
pub use fake_view::FAKE_PICTURE_BYTES;
pub use fake_views::FakeViews;
