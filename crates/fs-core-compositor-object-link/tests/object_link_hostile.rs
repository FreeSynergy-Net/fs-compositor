//! A value that tries to be TOML: it comes back as data, never as a second record or a changed reference.
//!
//! Pattern: Example-based row over the port.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use std::sync::{Arc, Mutex};

use common::{FORM, FakeDoor, caller, config, limits, records_of, window};
use fs_core_compositor_object_link::{
    ObjectLink, ObjectPage, ObjectReads, ObjectRefusal, ObjectRow, PageCursor, ROWS_PER_PAGE_MOST,
};
use fs_core_compositor_sources::{Caller, ModuleLink, ModuleName, Wanted, WindowId, read_forms};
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

/// A host that ignores the asked page size and always gives `rows` rows, and says there is more.
struct Flood {
    rows: usize,
}

impl ObjectReads for Flood {
    type Proof = (WindowId, Caller);
    fn list_page(
        &self,
        _: &str,
        _: &Self::Proof,
        _: Option<&PageCursor>,
        _: usize,
    ) -> Result<ObjectPage, ObjectRefusal> {
        Ok(ObjectPage {
            rows: (0..self.rows)
                .map(|number| ObjectRow {
                    id: format!("urn:uuid:0190a000-0000-7000-8000-{number:012}"),
                    values: vec![("name".to_owned(), format!("person {number}"))],
                })
                .collect(),
            next: Some(PageCursor("more".to_owned())),
        })
    }
}

fn flood_pages(rows: usize, rows_per_page: usize, max_bytes: u32, pages: u32) -> Vec<String> {
    let door = FakeDoor {
        refused: None,
        asked: Mutex::new(0),
    };
    let link = ObjectLink::new(
        Arc::new(door),
        Arc::new(Flood { rows }),
        config(rows_per_page),
    )
    .unwrap();
    let (win, who) = (window(1), caller("anna"));
    let connection = link
        .connect(
            &win,
            &who,
            &ModuleName::parse("people").unwrap(),
            &limits(max_bytes, pages),
        )
        .unwrap();
    let wanted = Wanted::new(win, who, vec![Reference::parse(FORM).unwrap()]);
    read_forms(connection.as_ref(), &wanted)
        .unwrap()
        .into_iter()
        .flat_map(|form| form.pages)
        .map(|page| String::from_utf8(page).unwrap())
        .collect()
}

#[test]
fn a_host_that_gives_more_rows_than_asked_is_cut_to_the_asked_size_and_partial() {
    let pages = flood_pages(50, 3, 65_536, 8);
    assert_eq!(pages.len(), 1, "the lost rows end the read");
    assert_eq!(records_of(&pages[0]).len(), 3, "cut to the asked size");
    assert!(pages[0].contains("partial = true"), "{}", pages[0]);
}

#[test]
fn a_page_never_exceeds_the_byte_bound_even_with_the_partial_flag() {
    for bound in [200_u32, 300, 457, 1000] {
        let pages = flood_pages(40, 40, bound, 8);
        for page in &pages {
            assert!(
                page.len() <= usize::try_from(bound).unwrap(),
                "bound {bound}: page of {} bytes",
                page.len()
            );
        }
    }
}

#[test]
fn the_rows_kept_are_the_largest_prefix_that_fits_the_bound() {
    for bound in [200_u32, 300, 457, 700, 1000] {
        let kept = records_of(&flood_pages(40, 40, bound, 8)[0]).len();
        assert!(kept > 0 && kept < 40, "bound {bound} cuts the page: {kept}");
        // the same page with one row more (read as a cut page with a bound that is no bound) is longer than the bound
        let one_more = &flood_pages(40, kept + 1, 16 * 1024 * 1024, 1)[0];
        assert_eq!(records_of(one_more).len(), kept + 1);
        assert!(
            one_more.len() > usize::try_from(bound).unwrap(),
            "bound {bound}: {kept} rows are not the largest prefix, {} bytes with one more",
            one_more.len()
        );
    }
}
