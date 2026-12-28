//! One table row per refusal code: a small change of the minimal description and the code it must be refused with.
//!
//! Pattern: Table-driven test (row = text change, expected code), plus the code catalog rows.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use common::{MINIMAL, minimal_with, read, read_with};
use fs_core_code::{ErrorCode, message_key};
use fs_engine_compositor::description::{
    DescriptionCode, KnownBlocks, ReadLimits, read_description,
};

#[test]
fn the_minimal_description_reads() {
    let description = read(MINIMAL).unwrap();
    assert_eq!(
        description.actions[0].at.as_ref().unwrap().as_str(),
        "block:main/list"
    );
}

type Row = (&'static str, &'static str, &'static str, DescriptionCode);

fn assert_refused(rows: &[Row]) {
    for (name, from, to, expected) in rows {
        assert_eq!(
            read(&minimal_with(from, to)).unwrap_err(),
            *expected,
            "{name}"
        );
    }
}

#[test]
fn a_malformed_text_is_refused_with_its_code() {
    let rows: [Row; 6] = [
        (
            "unknown key at the top",
            "id = \"demo\"",
            "id = \"demo\"\nsurprise = 1",
            DescriptionCode::KeyUnknown,
        ),
        (
            "unknown key in a place",
            "source = 1\n\n[[action]]",
            "source = 1\nparent = \"x\"\n\n[[action]]",
            DescriptionCode::KeyUnknown,
        ),
        (
            "missing id",
            "id = \"demo\"\n",
            "",
            DescriptionCode::KeyMissing,
        ),
        (
            "wrong type",
            "extends = \"net.example.Demo\"",
            "extends = 7",
            DescriptionCode::TypeWrong,
        ),
        (
            "bad name",
            "id = \"demo\"",
            "id = \"Demo\"",
            DescriptionCode::NameBad,
        ),
        (
            "sample too deep",
            "[[source]]",
            "[sample.a.b.c.d.e.f.g.h.i.j]\nx = 1\n\n[[source]]",
            DescriptionCode::SampleTooDeep,
        ),
    ];
    assert_refused(&rows);
}

#[test]
fn an_unknown_word_or_version_is_refused_with_its_code() {
    let rows: [Row; 9] = [
        (
            "unknown frame word",
            "frame = \"workbench\"",
            "frame = \"window\"",
            DescriptionCode::WordUnknown,
        ),
        (
            "trigger save",
            "trigger = \"activate\"",
            "trigger = \"save\"",
            DescriptionCode::TriggerUnknown,
        ),
        (
            "trigger not ported",
            "trigger = \"activate\"",
            "trigger = \"submit\"",
            DescriptionCode::TriggerNotPorted,
        ),
        (
            "unknown block",
            "block = \"grid\"",
            "block = \"detail\"",
            DescriptionCode::BlockUnknown,
        ),
        (
            "schema old",
            "schema = 4",
            "schema = 2",
            DescriptionCode::SchemaOld,
        ),
        (
            "schema new",
            "schema = 4",
            "schema = 5",
            DescriptionCode::SchemaNew,
        ),
        (
            "kind template",
            "kind = \"frontend\"",
            "kind = \"template\"",
            DescriptionCode::KindUnsupported,
        ),
        (
            "schema 4 with exec",
            "id = \"demo\"",
            "id = \"demo\"\nexec = \"fs-forms-run\"",
            DescriptionCode::ExecNotInSchema4,
        ),
        (
            "schema 3 without exec",
            "schema = 4",
            "schema = 3",
            DescriptionCode::KeyMissing,
        ),
    ];
    assert_refused(&rows);
}

#[test]
fn a_wrong_place_source_or_action_is_refused_with_its_code() {
    let two_selectors = "source = 1\n\n[[page.place.bind]]\nelem = \"bind:a\"\nslot = \"records\"\nnth = 0\nlock = true\ngrouping = \"g\"\n\n[[action]]";
    let rows: [Row; 7] = [
        (
            "block and frame",
            "block = \"grid\"",
            "block = \"grid\"\nframe = \"split\"",
            DescriptionCode::PlaceKindBad,
        ),
        (
            "neither block nor frame",
            "block = \"grid\"\nsource = 1",
            "source = 1",
            DescriptionCode::PlaceKindBad,
        ),
        (
            "two selectors",
            "source = 1\n\n[[action]]",
            two_selectors,
            DescriptionCode::BindSelectorTwice,
        ),
        (
            "element twice",
            "elem = \"action:add\"",
            "elem = \"page:main\"",
            DescriptionCode::ElementTwice,
        ),
        (
            "source number past the end",
            "source = 1\n\n[[action]]",
            "source = 2\n\n[[action]]",
            DescriptionCode::SourceNumberBad,
        ),
        (
            "source n not the position",
            "n = 1",
            "n = 2",
            DescriptionCode::SourceNumberBad,
        ),
        (
            "action names no place",
            "at = \"block:main/list\"\ntrigger",
            "at = \"block:main/none\"\ntrigger",
            DescriptionCode::ActionTargetUnknown,
        ),
    ];
    assert_refused(&rows);
}

#[test]
fn a_confirm_word_other_than_confirm_is_refused() {
    let text = minimal_with(
        "source = 1\ncommand = \"demo.add\"",
        "source = 1\ncommand = \"demo.add\"\nconfirm = \"choice\"",
    );
    assert_eq!(read(&text).unwrap_err(), DescriptionCode::WordUnknown);
}

#[test]
fn toml_that_is_not_toml_is_refused() {
    assert_eq!(
        read("schema = [").unwrap_err(),
        DescriptionCode::TomlInvalid
    );
}

#[test]
fn the_bounds_refuse_with_their_codes() {
    let tight = |change: fn(&mut ReadLimits)| {
        let mut limits = ReadLimits::default();
        change(&mut limits);
        limits
    };
    let big = format!("{MINIMAL}\n# {}", "x".repeat(200));
    assert_eq!(
        read_with(&big, tight(|l| l.input_bytes = 100)).unwrap_err(),
        DescriptionCode::InputTooLarge
    );
    assert!(
        read_with(MINIMAL, tight(|l| l.places = 1)).is_ok(),
        "one place fits"
    );
    let two_places = format!(
        "{MINIMAL}\n[[page.place]]\nelem = \"block:main/two\"\nat = \"two\"\nblock = \"grid\"\n"
    );
    assert_eq!(
        read_with(&two_places, tight(|l| l.places = 1)).unwrap_err(),
        DescriptionCode::TooMany
    );
    assert!(
        read_with(MINIMAL, tight(|l| l.pages = 1)).is_ok(),
        "one page fits"
    );
    let nested = minimal_with(
        "block = \"grid\"\nsource = 1",
        "frame = \"split\"\n\n[[page.place.place]]\nelem = \"block:main/in\"\nat = \"in\"\nblock = \"grid\"",
    );
    assert_eq!(
        read_with(&nested, tight(|l| l.nesting = 1)).unwrap_err(),
        DescriptionCode::NestingTooDeep
    );
}

#[test]
fn limits_above_the_code_ceiling_or_zero_are_refused() {
    for change in [
        (|l: &mut ReadLimits| l.pages = 0) as fn(&mut ReadLimits),
        |l| l.input_bytes = usize::MAX,
        |l| l.places = u32::MAX,
        |l| l.sample_depth = 33,
    ] {
        let mut limits = ReadLimits::default();
        change(&mut limits);
        let refusal = read_description(MINIMAL, &KnownBlocks::default(), limits).unwrap_err();
        assert_eq!(refusal.code(), DescriptionCode::LimitsBad);
    }
}

#[test]
fn the_codes_are_unique_kebab_words_with_their_message_key() {
    let mut seen = std::collections::HashSet::new();
    for code in DescriptionCode::ALL {
        let word = code.as_str();
        assert!(seen.insert(word), "{word} twice");
        assert!(
            word.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
            "{word}"
        );
        assert_eq!(
            message_key(*code),
            format!("core-compositor-description-error-{word}")
        );
    }
    assert_eq!(DescriptionCode::ALL.len(), 23);
}

#[test]
fn schema_3_reads_its_exec_as_a_migration_facet() {
    let text = minimal_with("schema = 4", "schema = 3\nexec = \"fs-forms-run\"");
    assert_eq!(read(&text).unwrap().exec.unwrap().as_str(), "fs-forms-run");
}
