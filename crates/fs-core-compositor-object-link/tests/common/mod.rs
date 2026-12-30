//! The helpers the rows of the object link share: ids, the fake door, the config, the limits and the page reader.
#![allow(dead_code)]

use std::sync::Mutex;
use std::time::Duration;

use fs_core_compositor_object_link::{Doorway, FormKind, ModuleSpec, ObjectLinkConfig};
use fs_core_compositor_sources::{
    Actor, Caller, Limits, ModuleName, Need, SourcesCode, SourcesRefusal, Subject, WindowId, refuse,
};
use fs_core_value::{ObjectId, Reference};

pub const FORM: &str = "urn:fs:form:people-list";

pub fn object_id(byte: u8) -> ObjectId {
    let mut bytes = [byte; 16];
    bytes[6] = 0x70;
    bytes[8] = 0x80;
    ObjectId::from_bytes(bytes).unwrap()
}

pub fn window(byte: u8) -> WindowId {
    WindowId(object_id(byte))
}

pub fn caller(subject: &str) -> Caller {
    Caller {
        subject: Subject(subject.to_owned()),
        actor: Actor("starter".to_owned()),
    }
}

/// The door: verifies every subject except `refused`; its proof says for which window and caller it was made.
pub struct FakeDoor {
    pub refused: Option<&'static str>,
    pub asked: Mutex<usize>,
}

impl Doorway for FakeDoor {
    type Proof = (WindowId, Caller);

    fn verified(&self, window: &WindowId, caller: &Caller) -> Result<Self::Proof, SourcesRefusal> {
        *self.asked.lock().unwrap() += 1;
        if self.refused == Some(caller.subject.0.as_str()) {
            return Err(refuse(SourcesCode::NotAdmitted));
        }
        Ok((*window, caller.clone()))
    }
}

pub fn config(rows_per_page: usize) -> ObjectLinkConfig {
    ObjectLinkConfig {
        modules: vec![ModuleSpec {
            module: ModuleName::parse("people").unwrap(),
            need: Need::at_least(2),
            forms: vec![FormKind {
                form: Reference::parse(FORM).unwrap(),
                kind: "people".to_owned(),
            }],
        }],
        rows_per_page,
    }
}

pub fn limits(bytes: u32, pages: u32) -> Limits {
    Limits::new(bytes, pages, Duration::from_secs(60)).unwrap()
}

pub fn records_of(page: &str) -> Vec<toml::Table> {
    let table: toml::Table = page.parse().expect("a page is TOML");
    match table.get("record") {
        Some(toml::Value::Array(rows)) => rows
            .iter()
            .map(|row| row.as_table().expect("a record is a table").clone())
            .collect(),
        _ => Vec::new(),
    }
}
