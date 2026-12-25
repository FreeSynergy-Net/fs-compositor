//! Deny row of the whole workspace: neither `Cargo.lock` nor any manifest names a crate whose name starts with `fs-kernel-` or `fs-lib-`
//! (the values come from `fs-core-value` and `fs-core-code`). The lock lists every crate of the tree, also those that come in through other
//! crates, so a dependency that drags one in is found here.
//!
//! Pattern: Example-based scan of the lock and of the manifests; mutant: a fake lock line `name = "fs-kernel-types"` -> flagged.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::fs;
use std::path::Path;

const FORBIDDEN_PREFIXES: [&str; 2] = ["fs-kernel-", "fs-lib-"];

fn forbidden(name: &str) -> bool {
    FORBIDDEN_PREFIXES
        .iter()
        .any(|prefix| name.starts_with(prefix))
}

/// The forbidden package names of a lock file (`name = "..."` lines).
fn in_lock(lock: &str) -> Vec<String> {
    lock.lines()
        .filter_map(|line| line.trim().strip_prefix("name = \""))
        .filter_map(|rest| rest.strip_suffix('"'))
        .filter(|name| forbidden(name))
        .map(str::to_owned)
        .collect()
}

/// The forbidden dependency names of a manifest (a key at the start of a line, before `=` or `.`).
fn in_manifest(manifest: &str) -> Vec<String> {
    manifest
        .lines()
        .filter_map(|line| line.trim().split(['=', '.', ' ']).next())
        .filter(|key| forbidden(key))
        .map(str::to_owned)
        .collect()
}

#[test]
fn the_lock_and_the_manifests_name_no_kernel_or_lib_crate() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let lock = fs::read_to_string(root.join("Cargo.lock")).unwrap();
    assert_eq!(in_lock(&lock), Vec::<String>::new(), "Cargo.lock");
    for entry in fs::read_dir(root.join("crates")).unwrap() {
        let manifest = entry.unwrap().path().join("Cargo.toml");
        if let Ok(text) = fs::read_to_string(&manifest) {
            assert_eq!(
                in_manifest(&text),
                Vec::<String>::new(),
                "{}",
                manifest.display()
            );
        }
    }
    let root_manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert_eq!(in_manifest(&root_manifest), Vec::<String>::new());
}

#[test]
fn the_scan_flags_a_fake_lock_line_and_a_fake_dependency() {
    let lock = "[[package]]\nname = \"fs-core-value\"\n[[package]]\nname = \"fs-kernel-types\"\nversion = \"1\"\n[[package]]\nname = \"fs-lib-x\"\n";
    assert_eq!(in_lock(lock), ["fs-kernel-types", "fs-lib-x"]);
    let manifest = "[dependencies]\nfs-core-value = \"1\"\nfs-kernel-types = { version = \"1\" }\nfs-lib-y.workspace = true\n";
    assert_eq!(in_manifest(manifest), ["fs-kernel-types", "fs-lib-y"]);
}
