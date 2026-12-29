//! A value that tries to be TOML: it comes back as data, never as a second record or a changed reference.
//!
//! Pattern: Example-based row over the port.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use std::sync::{Arc, Mutex};

use common::{FORM, FakeDoor, caller, config, limits, records_of, window};
use fs_compositor_object_link::{
    ObjectLink, ObjectPage, ObjectReads, ObjectRefusal, ObjectRow, PageCursor, ROWS_PER_PAGE_MOST,
};
use fs_compositor_sources::{Caller, ModuleLink, ModuleName, Wanted, WindowId, read_forms};
use fs_core_value::Reference;

#[test]
fn a_value_with_quotes_and_lines_comes_back_as_data() {
    struct Hostile;
    impl ObjectReads for Hostile {
        type Proof = (WindowId, Caller);
        fn list_page(
            &self,
            _: &str,
            _: &Self::Proof,
            _: Option<&PageCursor>,
            _: usize,
        ) -> Result<ObjectPage, ObjectRefusal> {
            Ok(ObjectPage {
                rows: vec![ObjectRow {
                    id: "urn:uuid:0190a000-0000-7000-8000-000000000001".to_owned(),
                    values: vec![
                        (
                            "name".to_owned(),
                            "x\"\n[[record]]\nid = \"evil\"".to_owned(),
                        ),
                        ("id".to_owned(), "evil".to_owned()),
                    ],
                }],
                next: None,
            })
        }
    }
    let door = FakeDoor {
        refused: None,
        asked: Mutex::new(0),
    };
    let link = ObjectLink::new(Arc::new(door), Arc::new(Hostile), config(10)).unwrap();
    let (win, who) = (window(1), caller("anna"));
    let connection = link
        .connect(
            &win,
            &who,
            &ModuleName::parse("people").unwrap(),
            &limits(65_536, 8),
        )
        .unwrap();
    let wanted = Wanted::new(win, who, vec![Reference::parse(FORM).unwrap()]);
    let page =
        String::from_utf8(read_forms(connection.as_ref(), &wanted).unwrap()[0].pages[0].clone())
            .unwrap();
    let records = records_of(&page);
    assert_eq!(
        records.len(),
        1,
        "no second record can be written by a value"
    );
    assert_eq!(
        records[0]["id"].as_str(),
        Some("urn:uuid:0190a000-0000-7000-8000-000000000001"),
        "the reference wins over a field named id"
    );
}

#[test]
fn a_page_size_of_zero_or_above_the_most_is_refused_when_the_link_is_made() {
    struct Nothing;
    impl ObjectReads for Nothing {
        type Proof = (WindowId, Caller);
        fn list_page(
            &self,
            _: &str,
            _: &Self::Proof,
            _: Option<&PageCursor>,
            _: usize,
        ) -> Result<ObjectPage, ObjectRefusal> {
            Err(ObjectRefusal::Unreachable)
        }
    }
    for (size, fine) in [
        (0, false),
        (1, true),
        (ROWS_PER_PAGE_MOST, true),
        (ROWS_PER_PAGE_MOST + 1, false),
        (usize::MAX, false),
    ] {
        let door = FakeDoor {
            refused: None,
            asked: Mutex::new(0),
        };
        let made = ObjectLink::new(Arc::new(door), Arc::new(Nothing), config(size));
        assert_eq!(made.is_ok(), fine, "page size {size}");
    }
}
