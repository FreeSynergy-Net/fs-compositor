//! The trusted layer of a window, filled ONLY from the facts of the window: the program identity, whether the data is a sample, who acts.
//! Nothing of the description reaches it, not even the program name.
//!
//! Pattern: Factory (one function builds the layer; the layer type itself is plain data).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine_contract::{AiMark, DisplayText, FrameFace, IconName, TrustedLayer};
use fs_engine_compositor_contract::WindowData;

use super::layout::Rect;
use super::refusal::{ComposeCode, ComposeRefusal, refuse};
use super::settings::ComposeSettings;
use crate::windows::ActorKind;

/// The identity of the program a window shows in the TRUSTED frame: its displayed name and its icon. It is resolved by the owner of
/// descriptions from the package identity (the frontend reference), never read from the text of a description.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgramIdentity {
    /// The displayed program name.
    pub program: DisplayText,
    /// The icon of the program.
    pub icon: IconName,
}

/// The trusted layer: a frame bar at the top (the program identity, with the sample label for a sample window), the AI mark when an AI
/// acts (always, never optional), the safe zone under the frame bar and no prompt (prompts open later).
pub(crate) fn layer(
    face: &ProgramIdentity,
    data: WindowData,
    actor: ActorKind,
    bar: Rect,
    settings: &ComposeSettings,
) -> Result<TrustedLayer, ComposeRefusal> {
    let text = match data {
        WindowData::Sample => format!(
            "{} {}",
            face.program.as_str(),
            settings.sample_label.as_str()
        ),
        _ => face.program.as_str().to_owned(),
    };
    let program =
        DisplayText::new(&text).map_err(|_| refuse(ComposeCode::TextBad, "what", "frame"))?;
    let geometry = bar.geometry()?;
    let mark = if actor == ActorKind::Ai {
        AiMark::Present
    } else {
        AiMark::Absent
    };
    Ok(TrustedLayer::new(
        FrameFace {
            program,
            icon: face.icon.clone(),
            geometry,
        },
        mark,
        geometry,
        None,
    ))
}
