//! Graph row of the contract crate: it depends on `fs-core-code` and `fs-core-value` only (no runner, shell, action, places, sources, rpc, socket or
//! process crate, no Blinc). Read from the manifest with `cargo metadata`-free scanning, so a new dependency line shows up at once.
//!
//! Pattern: Example-based manifest scan; mutant: add `fs-engine-compositor-kit` to `[dependencies]` -> red.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::fs;

/// The only dependencies the contract may have.
const ALLOWED: [&str; 2] = ["fs-core-code", "fs-core-value"];

/// Names (or name starts) the contract may never reach: the other compositor crates, the wire, the async runtime and Blinc.
const FORBIDDEN: [&str; 6] = [
    "fs-engine-compositor-sources",
    "fs-engine-compositor",
    "fs-engine-compositor-kit",
    "fs-rpc",
    "tokio",
    "blinc",
];

fn is_forbidden(name: &str) -> bool {
    FORBIDDEN.iter().any(|forbidden| {
        if *forbidden == "blinc" {
            name.starts_with("blinc")
        } else {
            name == *forbidden
        }
    })
}

fn dependency_names(manifest: &str) -> Vec<String> {
    let mut inside = false;
    let mut names = Vec::new();
    for line in manifest.lines() {
        if line.starts_with('[') {
            inside = line.contains("dependencies");
        } else if inside && !line.trim_start().starts_with('#') {
            names.extend(line.split_once('=').map(|(name, _)| name.trim().to_owned()));
        }
    }
    names.retain(|name| !name.is_empty());
    names
}

#[test]
fn the_contract_depends_on_the_value_crates_only() {
    let manifest = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    let found: Vec<String> = dependency_names(&manifest)
        .into_iter()
        .filter(|n| !ALLOWED.contains(&n.as_str()))
        .collect();
    assert!(
        found.is_empty(),
        "the contract depends on more than the two value crates: {found:?}"
    );
}

#[test]
fn the_contract_names_no_forbidden_crate() {
    let manifest = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    let found: Vec<String> = dependency_names(&manifest)
        .into_iter()
        .filter(|n| is_forbidden(n))
        .collect();
    assert!(found.is_empty(), "forbidden dependency: {found:?}");
}

#[test]
fn the_scan_sees_a_forbidden_name() {
    let manifest = "[package]\nname = \"x\"\n[dependencies]\nfs-core-value = \"1\"\nfs-engine-compositor-kit = { path = \"r\" }\nblinc-core = \"2\"\n[dev-dependencies]\nfs-rpc = \"1\"\n";
    let found: Vec<String> = dependency_names(manifest)
        .into_iter()
        .filter(|n| !ALLOWED.contains(&n.as_str()))
        .collect();
    assert_eq!(found, ["fs-engine-compositor-kit", "blinc-core", "fs-rpc"]);
    let forbidden: Vec<String> = found.into_iter().filter(|n| is_forbidden(n)).collect();
    assert_eq!(
        forbidden,
        ["fs-engine-compositor-kit", "blinc-core", "fs-rpc"]
    );
    assert!(
        is_forbidden("tokio")
            && is_forbidden("fs-engine-compositor")
            && !is_forbidden("fs-core-value")
    );
}
