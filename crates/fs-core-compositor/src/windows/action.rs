//! The hand-off of an action and the events of the compositor itself. An [`ActionRequest`] is DATA: a command word on a source, the
//! record it was aimed at and its parameters. The sink behind [`ActionSink`] is the workflow host later; here only the shape exists (no
//! tickets, no offers, no confirmation logic: the workflow decides what the `confirm` flag means).
//!
//! Pattern: Port (a trait with data-only types) + Value objects.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_contract::{EngineRefusal, WindowRef};
use fs_core_engine::TrustedEvent;
use fs_core_value::{PersonRef, Reference};

use super::actor::Actor;
use crate::compose::ShellWord;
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

/// Who a request is for: a command of a source of the description, or a word of the shell. The compositor holds no logic of a word of the
/// shell: it only names it, the sink answers it.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActionTarget {
    /// A command word on a source of the description.
    Command {
        /// The number of the source of the command.
        source: u32,
        /// The command word.
        command: CommandName,
    },
    /// A word of a module of the shell (a standard line of the program menu), declared by the table of the crate.
    Word {
        /// The module that answers (`shell`).
        module: Name,
        /// The word, with its flags (`human-only`).
        word: ShellWord,
    },
}

/// What a press on a node asks for: its target, the record the node showed (when it showed one), the parameters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionRequest {
    /// The window the press happened in.
    pub window: WindowRef,
    /// The command of a source or the word of the shell.
    pub target: ActionTarget,
    /// The record the node showed; `None` when the node showed none.
    pub record: Option<Reference>,
    /// The parameters (none yet: a press has none).
    pub params: Vec<ActionParam>,
    /// The description asked for a confirmation first; the workflow that runs the request decides what that means.
    pub confirm: bool,
}

impl ActionRequest {
    /// The command word of the request, whatever its target is.
    #[must_use]
    pub fn word(&self) -> &CommandName {
        match &self.target {
            ActionTarget::Command { command, .. } => command,
            ActionTarget::Word { word, .. } => word.word(),
        }
    }
}

/// What the sink answers to a request. The compositor closes a window only when the answer says so (or the window's own close gesture does).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionAnswer {
    /// Taken; the window stays.
    Done,
    /// Taken; the window the request came from closes.
    CloseWindow,
}

/// The hand-off of an action to the workflow host. The compositor only hands the request over; it runs nothing itself.
///
/// Pattern: Port. The subject AND the actor travel with the request: the workflow host judges the intersection.
pub trait ActionSink: Send + Sync {
    /// Takes the request of `subject`, acting through `actor`, and answers what the compositor does with the window.
    ///
    /// # Errors
    /// A refusal of the sink; the compositor passes it on unchanged.
    fn hand_off(
        &self,
        subject: &PersonRef,
        actor: &Actor,
        request: ActionRequest,
    ) -> Result<ActionAnswer, EngineRefusal>;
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
    /// The person changed the columns of a grid (resized, moved) and let go: the key of the grid and the text of the whole layout, for the host to
    /// write to the record of the person (`GridLayout::to_text`); the window is already drawn with it.
    GridLayoutChanged {
        /// The key of the grid.
        key: fs_object_grid_layout::GridKey,
        /// The text of the whole layout now.
        text: String,
    },
    /// A copy of a grid was refused (the text rules or the engine): the message key of the reason, for the host to show a short notice. Nothing
    /// was copied.
    CopyRefused {
        /// The message key of the refusal (`core-engine-error-clip-text-bad`, `core-engine-error-clipboard-unsupported`, ...).
        reason: String,
    },
    /// Nothing happened (the input hit nothing, or a node without a command, or a gesture that is not a press).
    Ignored,
}
