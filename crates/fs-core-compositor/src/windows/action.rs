//! The hand-off of an action and the events of the compositor itself. An [`ActionRequest`] is DATA: a command word on a source, the
//! record it was aimed at and its parameters. The sink behind [`ActionSink`] is the workflow host later; here only the shape exists (no
//! tickets, no offers, no confirmation logic: the workflow decides what the `confirm` flag means).
//!
//! Pattern: Port (a trait with data-only types) + Value objects.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_contract::{EngineRefusal, WindowRef};
use fs_core_engine_contract::TrustedEvent;
use fs_core_value::{PersonRef, Reference};

use super::actor::Actor;
use crate::description::{CommandName, Name};

/// One parameter of an action: a name and a value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionParam {
    /// The name of the parameter.
    pub name: Name,
    /// The value.
    pub value: ParamValue,
}

/// The value of a parameter of an action.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParamValue {
    /// A text.
    Text(String),
    /// A whole number.
    Number(i64),
    /// A yes or no.
    Flag(bool),
}

/// What a press on a node asks for: the command word of a source, the record the node showed (when it showed one), the parameters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionRequest {
    /// The window the press happened in.
    pub window: WindowRef,
    /// The number of the source of the command.
    pub source: u32,
    /// The command word.
    pub command: CommandName,
    /// The record the node showed; `None` when the node showed none.
    pub record: Option<Reference>,
    /// The parameters (none yet: a press has none).
    pub params: Vec<ActionParam>,
    /// The description asked for a confirmation first; the workflow that runs the request decides what that means.
    pub confirm: bool,
}

/// The hand-off of an action to the workflow host. The compositor only hands the request over; it runs nothing itself.
///
/// Pattern: Port. The subject AND the actor travel with the request: the workflow host judges the intersection.
pub trait ActionSink: Send + Sync {
    /// Takes the request of `subject`, acting through `actor`.
    ///
    /// # Errors
    /// A refusal of the sink; the compositor passes it on unchanged.
    fn hand_off(
        &self,
        subject: &PersonRef,
        actor: &Actor,
        request: ActionRequest,
    ) -> Result<(), EngineRefusal>;
}

/// An event the compositor handles itself (the trusted layer is never the client's).
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CompositorEvent {
    /// A gesture on the trusted layer of a window (a frame button, a prompt answer); no prompt logic yet.
    Trusted {
        /// The window.
        window: WindowRef,
        /// The event.
        event: TrustedEvent,
    },
}

/// What one input did.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InputOutcome {
    /// A press on a node with a command: the request was handed to the sink.
    HandedOff(ActionRequest),
    /// The input belonged to the trusted layer; the compositor took it.
    Trusted(CompositorEvent),
    /// Nothing happened (the input hit nothing, or a node without a command, or a gesture that is not a press).
    Ignored,
}
