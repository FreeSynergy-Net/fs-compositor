//! `fs-engine-compositor-contract`: the ONE entry contract of the display. Six words (open, open target, render, raise, close, status) and the
//! polled events, as the trait [`Engine`] with its data types. The contract only: no implementation, no socket, no process, no
//! draw engine. The starter depends on this crate and on nothing else of the display; the in-process engine is another crate.
//!
//! Every id is typed and opaque. No field is a permission or a capability: the door stays the only rights check, and the proof of
//! the actor travels on the connection, not in the data. The contract has no word to act and none to undo.
//!
//! The same six words are spelled in `engine.capnp` next to this crate.
//!
//! # Isolation
//!
//! These rows hold for every engine behind the contract; the contract has no word that could break them (row test
//! `tests/isolation.rs`).
//!
//! 1. A client never sees another window's input or pixels.
//! 2. No client reads keys globally.
//! 3. A screen capture happens only through `capture.take`: human only, never for an AI seat.
//! 4. Clipboard and drag-and-drop are read only on a person's paste or drop gesture, into the client's own focused window.
//! 5. A client cannot inject input into another window and cannot steal focus.
//! 6. A client cannot read back the composed scene.
//! 7. Trusted surfaces (the frame with the program identity, the AI mark, the safe zone, the vault and door prompt) are drawn by
//!    the compositor itself, never by components.
//!
//! Pattern: Port (a trait with data-only types); the engine behind it is chosen in one place by the caller.
//!
//! Written with AI help (Claude Sonnet 5.5).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod engine;
mod event;
mod ids;
mod picture;
mod refusal;
mod size;
mod window;

pub use engine::Engine;
pub use event::{EVENT_RING_MINIMUM, EngineEvent, EventBatch, EventCursor};
pub use ids::{ActorRef, FrontendRef, LookRef, ScopeRef, StartView, Target, WindowRef};
pub use picture::{Picture, PictureFormat};
pub use refusal::{EngineCode, EngineRefusal, refuse};
pub use size::{RENDER_SIZE_CODE_CEILING, Size, SizeCeiling};
pub use window::{
    Closed, EngineKind, EngineReadiness, EngineStatus, OpenWindow, Placement, Position, WindowData,
    WindowExit, WindowState, WindowStatus,
};
