//! Graph row of the adapter: it depends on the sources port, the module host, the connector client, the module contract, the Cap'n Proto
//! runtime of the `page` word and the values of the port signatures only (no old-family crate, no compositor or engine
//! crate: the display never depends on this crate, and this crate never on the display). Read from the manifest.
//!
//! Pattern: Example-based manifest scan; mutant: add `fs-core-compositor` to `[dependencies]` -> red.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::fs;

/// The only dependencies the adapter may have.
const ALLOWED: [&str; 7] = [
    "fs-core-compositor-sources",
    "fs-core-module",
    "fs-core-connector",
    "fs-core-contract",
    "capnp",
    "fs-core-code",
    "fs-core-value",
];
/// Tests may use a temporary folder and nothing else.
const ALLOWED_DEV: [&str; 1] = ["tempfile"];

fn dependency_names(manifest: &str, section: &str) -> Vec<String> {
    let mut inside = false;
    let mut names = Vec::new();
    for line in manifest.lines() {
        if line.starts_with('[') {
            inside = line.trim() == format!("[{section}]");
        } else if inside && !line.trim_start().starts_with('#') {
            names.extend(line.split_once('=').map(|(name, _)| name.trim().to_owned()));
        }
    }
    names.retain(|name| !name.is_empty());
    names
}

fn forbidden(manifest: &str) -> Vec<String> {
    let normal = dependency_names(manifest, "dependencies")
        .into_iter()
        .filter(|n| !ALLOWED.contains(&n.as_str()));
    let dev = dependency_names(manifest, "dev-dependencies")
        .into_iter()
        .filter(|n| !ALLOWED_DEV.contains(&n.as_str()));
    let build = dependency_names(manifest, "build-dependencies");
    normal.chain(dev).chain(build).collect()
}

#[test]
fn the_adapter_depends_on_its_allowed_list_only() {
    let manifest = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    let found = forbidden(&manifest);
    assert!(
        found.is_empty(),
        "the adapter depends on more than its list: {found:?}"
    );
}

#[test]
fn no_other_crate_of_the_workspace_depends_on_the_adapter() {
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for entry in fs::read_dir(crates).unwrap() {
        let path = entry.unwrap().path();
        let manifest = path.join("Cargo.toml");
        if path.ends_with("fs-core-compositor-module-link") || !manifest.exists() {
            continue;
        }
        let text = fs::read_to_string(&manifest).unwrap();
        assert!(
            !text.contains("fs-core-compositor-module-link"),
            "{} names the adapter",
            manifest.display()
        );
    }
}

#[test]
fn the_scan_sees_a_forbidden_name() {
    let manifest = "[package]\nname = \"x\"\n[dependencies]\nfs-core-module = \"1\"\nfs-core-compositor = { path = \"r\" }\nfs-rpc = \"2\"\n[dev-dependencies]\ntempfile = \"3\"\ntokio = \"1\"\n";
    assert_eq!(
        forbidden(manifest),
        ["fs-core-compositor", "fs-rpc", "tokio"]
    );
}
