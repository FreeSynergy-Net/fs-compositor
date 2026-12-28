//! Graph row of the port crate: it depends on `fs-core-code` and `fs-core-value` only (no fs-rpc, socket, process, registry-reading, runner, shell,
//! action, places or engine crate, no Blinc). Read from the manifest, so a new dependency line shows up at once.
//!
//! Pattern: Example-based manifest scan; mutant: add `fs-rpc` to `[dependencies]` -> red.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::fs;

/// The only dependencies the port may have.
const ALLOWED: [&str; 2] = ["fs-core-code", "fs-core-value"];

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

fn forbidden(manifest: &str) -> Vec<String> {
    dependency_names(manifest)
        .into_iter()
        .filter(|n| !ALLOWED.contains(&n.as_str()))
        .collect()
}

#[test]
fn the_port_depends_on_the_value_crates_only() {
    let manifest = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    let found = forbidden(&manifest);
    assert!(
        found.is_empty(),
        "the port depends on more than the two value crates: {found:?}"
    );
}

#[test]
fn the_scan_sees_a_forbidden_name() {
    let manifest = "[package]\nname = \"x\"\n[dependencies]\nfs-core-value = \"1\"\nfs-rpc = { path = \"r\" }\nfs-engine-compositor-contract = \"2\"\n[dev-dependencies]\ntokio = \"1\"\n";
    assert_eq!(
        forbidden(manifest),
        ["fs-rpc", "fs-engine-compositor-contract", "tokio"]
    );
}
