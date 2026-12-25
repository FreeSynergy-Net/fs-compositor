//! Tests: the contract file of the first light reads, and each of the six blocks says what it takes.

use fs_core_component::{BlockName, Catalog, CatalogProblem, NameProblem};

fn name(text: &str) -> BlockName {
    BlockName::parse(text).expect("a block name")
}

#[test]
fn the_first_light_has_exactly_the_six_blocks() {
    let catalog = Catalog::first_light();
    let names: Vec<&str> = catalog.names().map(BlockName::as_str).collect();
    assert_eq!(
        names,
        [
            "detail-page",
            "empty-state",
            "form-field",
            "grid",
            "select",
            "table"
        ]
    );
}

#[test]
fn select_requires_its_options_and_the_label_of_an_option() {
    let catalog = Catalog::first_light();
    let select = catalog.get(&name("select")).expect("select");
    let required: Vec<&str> = select.required().map(|s| s.slot.as_str()).collect();
    assert_eq!(required, ["options", "option-label"]);
    assert!(select.has_state("open"));
    assert!(select.has_part("listbox"));
    assert_eq!(select.reports, ["choice"]);
}

#[test]
fn the_empty_state_takes_up_to_four_actions_and_the_form_field_one_record() {
    let catalog = Catalog::first_light();
    let empty = catalog.get(&name("empty-state")).expect("empty-state");
    assert_eq!(empty.slot("activate").and_then(|s| s.repeat), Some(4));
    let field = catalog.get(&name("form-field")).expect("form-field");
    assert!(field.slot("record").is_some_and(|s| s.required));
}

#[test]
fn a_block_name_has_one_rule() {
    for (bad, why) in [
        ("", NameProblem::Shape),
        ("Table", NameProblem::Shape),
        ("a_b", NameProblem::Character),
        ("a--b", NameProblem::Hyphen),
        ("a-", NameProblem::Hyphen),
    ] {
        assert_eq!(BlockName::parse(bad), Err(why), "{bad:?}");
    }
    assert!(BlockName::parse("detail-page").is_ok());
}

#[test]
fn a_file_that_does_not_read_or_names_a_block_badly_is_refused() {
    assert!(matches!(
        Catalog::read("[block"),
        Err(CatalogProblem::Unreadable(_))
    ));
    assert!(matches!(
        Catalog::read("[block.Bad]\nsummary = \"x\"\n"),
        Err(CatalogProblem::Name(..))
    ));
}

#[test]
fn the_empty_state_values_match_its_block() {
    use fs_core_component::empty_state::{BLOCK, MOST_ACTIONS};
    let catalog = Catalog::first_light();
    let block = catalog.get(&name(BLOCK)).expect("the block");
    assert_eq!(
        block.slot("activate").and_then(|s| s.repeat),
        u32::try_from(MOST_ACTIONS).ok()
    );
}
