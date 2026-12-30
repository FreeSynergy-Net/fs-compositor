//! Rows of the object link over fakes of the door and the host: who is admitted, what a read gives, the bounds, the proof of the window.
//!
//! Pattern: Example-based rows over the port.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use std::sync::{Arc, Mutex};

use common::{FORM, FakeDoor, caller, config, limits, records_of, window};
use fs_core_compositor_object_link::{
    ObjectLink, ObjectPage, ObjectReads, ObjectRefusal, ObjectRow, PageCursor,
};
use fs_core_compositor_sources::{
    Caller, Limits, ModuleLink, ModuleName, SourcesCode, SourcesRefusal, Wanted, WindowId,
    read_forms,
};
use fs_core_value::Reference;

/// The host: `total` records of the kind `people` in pages of the asked size; it notes the proof of every call.
struct FakeHost {
    total: usize,
    answer: Option<ObjectRefusal>,
    proofs: Mutex<Vec<(WindowId, Caller)>>,
}

impl ObjectReads for FakeHost {
    type Proof = (WindowId, Caller);

    fn list_page(
        &self,
        kind: &str,
        proof: &Self::Proof,
        after: Option<&PageCursor>,
        limit: usize,
    ) -> Result<ObjectPage, ObjectRefusal> {
        self.proofs.lock().unwrap().push(proof.clone());
        if let Some(refusal) = self.answer {
            return Err(refusal);
        }
        if kind != "people" {
            return Err(ObjectRefusal::KindUnknown);
        }
        let start: usize = after.map_or(0, |cursor| cursor.0.parse().unwrap());
        let end = (start + limit).min(self.total);
        let rows = (start..end)
            .map(|n| ObjectRow {
                id: format!("urn:uuid:0190a000-0000-7000-8000-{n:012x}"),
                values: vec![("name".to_owned(), format!("Person {n}"))],
            })
            .collect();
        let next = (end < self.total).then(|| PageCursor(end.to_string()));
        Ok(ObjectPage { rows, next })
    }
}

fn link(total: usize, rows_per_page: usize) -> ObjectLink<FakeDoor, FakeHost> {
    let door = FakeDoor {
        refused: Some("stranger"),
        asked: Mutex::new(0),
    };
    let host = FakeHost {
        total,
        answer: None,
        proofs: Mutex::new(Vec::new()),
    };
    ObjectLink::new(Arc::new(door), Arc::new(host), config(rows_per_page)).unwrap()
}

fn read(link: &ObjectLink<FakeDoor, FakeHost>, lim: Limits) -> Result<Vec<String>, SourcesRefusal> {
    let (win, who) = (window(1), caller("anna"));
    let connection = link.connect(&win, &who, &ModuleName::parse("people").unwrap(), &lim)?;
    let wanted = Wanted::new(win, who, vec![Reference::parse(FORM).unwrap()]);
    let data = read_forms(connection.as_ref(), &wanted)?;
    Ok(data[0]
        .pages
        .iter()
        .map(|page| String::from_utf8(page.clone()).unwrap())
        .collect())
}

#[test]
fn a_caller_the_door_does_not_verify_is_admitted_nowhere() {
    let link = link(1, 10);
    assert_eq!(link.admitted(&window(1), &caller("anna")).len(), 1);
    assert!(
        link.admitted(&window(1), &caller("stranger")).is_empty(),
        "a caller that is not admitted sees no form"
    );
    let refused = link.connect(
        &window(1),
        &caller("stranger"),
        &ModuleName::parse("people").unwrap(),
        &limits(65_536, 8),
    );
    assert_eq!(refused.err().unwrap().code(), SourcesCode::NotAdmitted);
}

#[test]
fn a_module_that_is_not_configured_is_not_admitted() {
    let link = link(1, 10);
    let other = ModuleName::parse("other").unwrap();
    let refused = link.connect(&window(1), &caller("anna"), &other, &limits(65_536, 8));
    assert_eq!(refused.err().unwrap().code(), SourcesCode::NotAdmitted);
}

#[test]
fn the_pages_of_a_form_hold_every_record_with_its_reference() {
    let pages = read(&link(5, 2), limits(65_536, 8)).unwrap();
    assert_eq!(pages.len(), 3, "5 records in pages of 2");
    let all: Vec<toml::Table> = pages.iter().flat_map(|page| records_of(page)).collect();
    assert_eq!(all.len(), 5);
    assert_eq!(all[4]["name"].as_str(), Some("Person 4"));
    assert_eq!(
        all[0]["id"].as_str(),
        Some("urn:uuid:0190a000-0000-7000-8000-000000000000")
    );
    assert!(
        pages.iter().all(|page| !page.contains("partial")),
        "an uncut read is not partial"
    );
}

#[test]
fn a_read_that_hits_the_page_count_is_cut_and_says_partial_on_its_last_page() {
    let pages = read(&link(10, 2), limits(65_536, 2)).unwrap();
    assert_eq!(pages.len(), 2);
    assert!(!pages[0].contains("partial"));
    assert!(pages[1].contains("partial = true"), "{}", pages[1]);
}

#[test]
fn a_page_over_the_byte_bound_loses_rows_from_its_end_and_is_partial() {
    let first = read(&link(3, 3), limits(65_536, 8)).unwrap();
    let one_row = records_of(&first[0])
        .first()
        .map(|_| first[0].len() / 3 + 40)
        .unwrap();
    let pages = read(&link(3, 3), limits(u32::try_from(one_row).unwrap(), 8)).unwrap();
    assert_eq!(pages.len(), 1);
    assert!(records_of(&pages[0]).len() < 3, "rows were left out");
    assert!(pages[0].contains("partial = true"));
}

#[test]
fn every_read_asks_the_door_again_for_its_own_window_and_caller() {
    let door = FakeDoor {
        refused: None,
        asked: Mutex::new(0),
    };
    let host = Arc::new(FakeHost {
        total: 1,
        answer: None,
        proofs: Mutex::new(Vec::new()),
    });
    let door = Arc::new(door);
    let link = ObjectLink::new(Arc::clone(&door), Arc::clone(&host), config(10)).unwrap();
    let form = Reference::parse(FORM).unwrap();
    let module = ModuleName::parse("people").unwrap();
    for (win, who) in [(window(1), caller("anna")), (window(2), caller("ben"))] {
        let connection = link
            .connect(&win, &who, &module, &limits(65_536, 8))
            .unwrap();
        let wanted = Wanted::new(win, who, vec![form.clone()]);
        read_forms(connection.as_ref(), &wanted).unwrap();
    }
    let proofs = host.proofs.lock().unwrap().clone();
    assert_eq!(
        proofs,
        vec![(window(1), caller("anna")), (window(2), caller("ben"))],
        "each read of the host carries the proof made for its own window and caller"
    );
    assert_eq!(
        *door.asked.lock().unwrap(),
        4,
        "asked at connect and at read, twice"
    );
}

#[test]
fn the_host_refusals_become_the_codes_of_the_port() {
    for (answer, code) in [
        (ObjectRefusal::NotAllowed, SourcesCode::NotAdmitted),
        (ObjectRefusal::Unreachable, SourcesCode::Unreachable),
        (ObjectRefusal::KindUnknown, SourcesCode::FormUnknown),
    ] {
        let door = FakeDoor {
            refused: None,
            asked: Mutex::new(0),
        };
        let host = FakeHost {
            total: 1,
            answer: Some(answer),
            proofs: Mutex::new(Vec::new()),
        };
        let link = ObjectLink::new(Arc::new(door), Arc::new(host), config(10)).unwrap();
        assert_eq!(read(&link, limits(65_536, 8)).unwrap_err().code(), code);
    }
}

#[test]
fn a_form_the_module_does_not_declare_is_unknown() {
    let link = link(1, 10);
    let (win, who) = (window(1), caller("anna"));
    let connection = link
        .connect(
            &win,
            &who,
            &ModuleName::parse("people").unwrap(),
            &limits(65_536, 8),
        )
        .unwrap();
    let wanted = Wanted::new(
        win,
        who,
        vec![Reference::parse("urn:fs:form:nothing").unwrap()],
    );
    let refused = read_forms(connection.as_ref(), &wanted).unwrap_err();
    assert_eq!(refused.code(), SourcesCode::FormUnknown);
}
