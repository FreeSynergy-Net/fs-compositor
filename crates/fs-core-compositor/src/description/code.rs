//! The refusals of the description reader: stable codes with typed parameters, never a sentence (ADR 0057). The program words them
//! under the key `core-compositor-description-error-<code>`. Parameters: `at` is the path of the node (such as `page[0].place[2]`),
//! `key` the key of the table.
//!
//! Pattern: Value object + catalog (`ErrorCode` of fs-core-code).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_code::{Coded, ErrorCode};

/// The stable codes of the description reader. Variants are never renamed or reused.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DescriptionCode {
    /// `{what, value, ceiling}`: a limit given as data is 0 or above its code ceiling.
    LimitsBad,
    /// `{bytes, ceiling}`: the input is longer than the byte ceiling.
    InputTooLarge,
    /// `{line}`: the text is not TOML.
    TomlInvalid,
    /// `{at, key}`: a key nobody reads (a description is a contract; nothing is ignored).
    KeyUnknown,
    /// `{at, key}`: a required key is missing.
    KeyMissing,
    /// `{at, key}`: the value has the wrong type (or a number that does not fit).
    TypeWrong,
    /// `{at, key, what}`: a name, id, command or text does not fit its grammar.
    NameBad,
    /// `{at, key, word}`: a closed word is not one of its words.
    WordUnknown,
    /// `{at, word}`: the trigger word is not defined at all (such as `save`).
    TriggerUnknown,
    /// `{at, word}`: the trigger word is defined by the old layout crate but no description uses it, so it is not ported.
    TriggerNotPorted,
    /// `{at, block}`: the block name is not in the supplied list of known names.
    BlockUnknown,
    /// `{found, known}`: the schema number is older than the oldest known one.
    SchemaOld,
    /// `{found, known}`: the schema number is newer than the newest known one.
    SchemaNew,
    /// `{kind}`: the `kind` is not `frontend` (templates and fills are not ported).
    KindUnsupported,
    /// `{what, count, ceiling}`: a list or the tree has more nodes than its limit.
    TooMany,
    /// `{at, ceiling}`: places or menu lines are nested deeper than the limit.
    NestingTooDeep,
    /// `{at}`: a place holds both `block` and `frame`, or neither.
    PlaceKindBad,
    /// `{at}`: a bind holds more than one of `field`, `grouping`, `order`, `command`, `lock`.
    BindSelectorTwice,
    /// `{element}`: two nodes carry the same `elem`.
    ElementTwice,
    /// `{at, source, count}`: a source number is 0, above the number of sources, or `n` is not the position.
    SourceNumberBad,
    /// `{at, element}`: an action names a place that does not exist.
    ActionTargetUnknown,
    /// `{at}`: the `[sample]` section is nested deeper than the limit.
    SampleTooDeep,
    /// `{at, key}`: a schema 4 description names `exec`; schema 4 has no runner key (the program opens as `fs-<name>` and the starter hands the render to the compositor).
    ExecNotInSchema4,
}

impl ErrorCode for DescriptionCode {
    const PREFIX: &'static str = "core-compositor-description-error-";
    const ALL: &'static [Self] = &[
        Self::LimitsBad,
        Self::InputTooLarge,
        Self::TomlInvalid,
        Self::KeyUnknown,
        Self::KeyMissing,
        Self::TypeWrong,
        Self::NameBad,
        Self::WordUnknown,
        Self::TriggerUnknown,
        Self::TriggerNotPorted,
        Self::BlockUnknown,
        Self::SchemaOld,
        Self::SchemaNew,
        Self::KindUnsupported,
        Self::TooMany,
        Self::NestingTooDeep,
        Self::PlaceKindBad,
        Self::BindSelectorTwice,
        Self::ElementTwice,
        Self::SourceNumberBad,
        Self::ActionTargetUnknown,
        Self::SampleTooDeep,
        Self::ExecNotInSchema4,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::LimitsBad => "limits-bad",
            Self::InputTooLarge => "input-too-large",
            Self::TomlInvalid => "toml-invalid",
            Self::KeyUnknown => "key-unknown",
            Self::KeyMissing => "key-missing",
            Self::TypeWrong => "type-wrong",
            Self::NameBad => "name-bad",
            Self::WordUnknown => "word-unknown",
            Self::TriggerUnknown => "trigger-unknown",
            Self::TriggerNotPorted => "trigger-not-ported",
            Self::BlockUnknown => "block-unknown",
            Self::SchemaOld => "schema-old",
            Self::SchemaNew => "schema-new",
            Self::KindUnsupported => "kind-unsupported",
            Self::TooMany => "too-many",
            Self::NestingTooDeep => "nesting-too-deep",
            Self::PlaceKindBad => "place-kind-bad",
            Self::BindSelectorTwice => "bind-selector-twice",
            Self::ElementTwice => "element-twice",
            Self::SourceNumberBad => "source-number-bad",
            Self::ActionTargetUnknown => "action-target-unknown",
            Self::SampleTooDeep => "sample-too-deep",
            Self::ExecNotInSchema4 => "exec-not-in-schema-4",
        }
    }
}

/// A refusal of the description reader: a code with typed parameters.
pub type DescriptionRefusal = Coded<DescriptionCode>;

/// A refusal at a node of the description.
#[must_use]
pub fn refuse_at(code: DescriptionCode, at: &str) -> DescriptionRefusal {
    Coded::new(code).with_text("at", at)
}
