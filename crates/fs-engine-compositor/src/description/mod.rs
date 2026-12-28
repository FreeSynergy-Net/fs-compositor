//! The description of a frontend: the typed model and its ONE reader. Read only; nothing is written back. What travels from the old
//! layout crate is what the measured use of real descriptions shows (`CHECKLIST.md` lists what was dropped and why).
//!
//! Pattern: Facade over a model (`model`), a bounded reader (`read`) and its refusals (`code`).
//!
//! Written with AI help (Claude Sonnet 5.5).

mod check;
mod code;
mod fields;
mod limits;
mod model;
mod names;
mod read;
mod read_menu;
mod read_place;
mod sample;
mod words;

pub use code::{DescriptionCode, DescriptionRefusal, refuse_at};
pub use limits::{
    ACTIONS_CEILING, INPUT_BYTES_CEILING, MENU_LINES_CEILING, MESSAGES_CEILING, NESTING_CEILING,
    OTHER_ROWS_CEILING, PAGES_CEILING, PLACES_CEILING, ReadLimits, SAMPLE_DEPTH_CEILING,
    SOURCES_CEILING,
};
pub use model::{
    Action, Bind, BindFrom, BlockPlace, Description, FramePlace, MenuLine, Message, Page, Place,
    PlaceContent, Requires, Schema, Setting, Source, View, ViewOrder,
};
pub use names::{
    CommandName, ELEMENT_ID_MAX, ElementId, FieldName, KnownBlocks, NAME_MAX, Name,
    SCOPE_TOKEN_MAX, ScopeToken, TEXT_MAX, Text,
};
pub use read::read_description;
pub use sample::{Sample, SampleValue};
pub use words::{
    BindRole, Confirmation, DROPPED_TRIGGER_WORDS, MenuCondition, MenuKind, Navigation, OrderBy,
    PageFrame, PlaceFrame, Trigger, Word,
};
