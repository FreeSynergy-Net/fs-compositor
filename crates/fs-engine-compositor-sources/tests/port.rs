//! Rows of the port types: names, limits (K1), codes.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_code::{ErrorCode, message_key};
use fs_core_value::{ObjectId, Reference};
use fs_engine_compositor_sources::{
    Actor, Caller, FormData, IDLE_DROP_CODE_CEILING, Limits, MAX_PAGE_BYTES_CODE_CEILING,
    MAX_PAGES_CODE_CEILING, ModuleName, ModuleRead, SourcesCode, SourcesRefusal, Subject, Wanted,
    WindowId, read_forms,
};
use std::cell::Cell;
use std::time::Duration;

#[test]
fn a_module_name_is_parsed_once() {
    assert_eq!(
        ModuleName::parse("fs-module-tasks").unwrap().as_str(),
        "fs-module-tasks"
    );
    for bad in [
        "",
        "-a",
        "a-",
        "a--b",
        "Tasks",
        "a b",
        "a/b",
        &"a".repeat(65),
    ] {
        assert!(ModuleName::parse(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn limits_refuse_zero_and_a_value_above_the_code_ceiling() {
    let ok = Limits::new(1024, 4, Duration::from_secs(30)).unwrap();
    assert_eq!(ok.idle_drop(), Duration::from_secs(30));
    assert!(Limits::new(1024, 4, IDLE_DROP_CODE_CEILING).is_ok());
    assert!(
        Limits::new(
            MAX_PAGE_BYTES_CODE_CEILING,
            MAX_PAGES_CODE_CEILING,
            Duration::from_secs(1)
        )
        .is_ok()
    );
    for bad in [
        Limits::new(0, 4, Duration::from_secs(1)),
        Limits::new(1, 0, Duration::from_secs(1)),
        Limits::new(1, 1, Duration::ZERO),
        Limits::new(1, 1, IDLE_DROP_CODE_CEILING + Duration::from_secs(1)),
        Limits::new(MAX_PAGE_BYTES_CODE_CEILING + 1, 1, Duration::from_secs(1)),
        Limits::new(1, MAX_PAGES_CODE_CEILING + 1, Duration::from_secs(1)),
    ] {
        assert_eq!(bad.unwrap_err().code(), SourcesCode::LimitsBad);
    }
}

#[test]
fn every_code_has_a_unique_key() {
    let mut keys: Vec<String> = SourcesCode::ALL.iter().map(|c| message_key(*c)).collect();
    assert!(
        keys.iter()
            .all(|k| k.starts_with("core-compositor-sources-error-"))
    );
    keys.sort();
    keys.dedup();
    assert_eq!(keys.len(), SourcesCode::ALL.len());
    assert!(keys.contains(&"core-compositor-sources-error-unreachable".to_owned()));
    assert!(keys.contains(&"core-compositor-sources-error-version-too-old".to_owned()));
}

fn caller(actor: &str) -> Caller {
    Caller {
        subject: Subject("person-1".to_owned()),
        actor: Actor(actor.to_owned()),
    }
}

/// An implementer that knows no window rule: it only counts how often it is asked to read.
struct Counting {
    window: WindowId,
    caller: Caller,
    reads: Cell<u32>,
}

impl ModuleRead for Counting {
    fn window(&self) -> &WindowId {
        &self.window
    }
    fn caller(&self) -> &Caller {
        &self.caller
    }
    fn level(&self) -> u32 {
        1
    }
    fn read_bound(&self, _forms: &[Reference]) -> Result<Vec<FormData>, SourcesRefusal> {
        self.reads.set(self.reads.get() + 1);
        Ok(Vec::new())
    }
    fn beat(&self) -> Result<(), SourcesRefusal> {
        Ok(())
    }
}

#[test]
fn the_port_entry_refuses_another_window_before_the_connection_is_asked() {
    let connection = Counting {
        window: WindowId(object_id(1)),
        caller: caller("starter"),
        reads: Cell::new(0),
    };
    let other = Wanted::new(WindowId(object_id(2)), caller("starter"), Vec::new());
    let refused = read_forms(&connection, &other).unwrap_err();
    assert_eq!(refused.code(), SourcesCode::WindowMismatch);
    let keys: Vec<&str> = refused.params().map(|(key, _)| key).collect();
    assert_eq!(keys, ["wanted", "bound"]);
    assert_eq!(
        connection.reads.get(),
        0,
        "the implementer was asked for another window"
    );
    let own = Wanted::new(WindowId(object_id(1)), caller("starter"), Vec::new());
    read_forms(&connection, &own).unwrap();
    assert_eq!(connection.reads.get(), 1);
    // the same window, another actor: refused by the same entry, before the connection is asked
    let ai = Wanted::new(WindowId(object_id(1)), caller("ai-seat"), Vec::new());
    let refused = read_forms(&connection, &ai).unwrap_err();
    assert_eq!(refused.code(), SourcesCode::CallerMismatch);
    assert_eq!(refused.params().count(), 0);
    assert_eq!(connection.reads.get(), 1);
    // another subject, the same actor name: refused too
    let stranger = Caller {
        subject: Subject("person-2".to_owned()),
        actor: Actor("starter".to_owned()),
    };
    let other = Wanted::new(WindowId(object_id(1)), stranger, Vec::new());
    assert_eq!(
        read_forms(&connection, &other).unwrap_err().code(),
        SourcesCode::CallerMismatch
    );
}

/// An object id of version 7 made of `byte`.
fn object_id(byte: u8) -> ObjectId {
    let mut bytes = [byte; 16];
    bytes[6] = 0x70;
    bytes[8] = 0x80;
    ObjectId::from_bytes(bytes).unwrap()
}
