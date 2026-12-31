//! The `caiv` program over the shipped declarations.

#![cfg(feature = "cli")]

use std::path::Path;
use std::process::{Command, Output};

fn caiv(args: &[&str], dir: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_caiv"))
        .args(args)
        .arg("--vendors")
        .arg(dir)
        .output()
        .expect("run caiv")
}

fn json(out: &Output) -> serde_json::Value {
    serde_json::from_slice(&out.stdout).expect("json")
}

fn shipped() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/vendors"))
}

#[test]
fn the_shipped_vendors_check_and_list() {
    let all = caiv::built_in_vendors().expect("vendors").len();
    let out = caiv(&["check", "--json"], shipped());
    assert!(out.status.success());
    let report = json(&out);
    assert_eq!(
        (&report["ok"], &report["vendors"], &report["errors"]),
        (&true.into(), &all.into(), &serde_json::json!([]))
    );
    // Nothing shipped is dated yet, and that is no error.
    assert!(!report["notices"].as_array().expect("notices").is_empty());

    let listed = json(&caiv(&["list", "--json"], shipped()));
    let names: Vec<&str> = listed
        .as_array()
        .expect("array")
        .iter()
        .map(|v| v["name"].as_str().expect("name"))
        .collect();
    assert_eq!(names.len(), all);
    assert!(names.contains(&"google"));
}

#[test]
fn a_bad_declaration_is_1_and_a_missing_directory_is_2() {
    let dir = tempfile::tempdir().expect("temp dir");
    std::fs::write(dir.path().join("bad.toml"), "titel = \"x\"\n").expect("write");
    let out = caiv(&["check", "--json"], dir.path());
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(json(&out)["ok"], false);
    assert_eq!(caiv(&["list"], dir.path()).status.code(), Some(1));

    let none = dir.path().join("none");
    assert_eq!(caiv(&["check"], &none).status.code(), Some(2));
    assert_eq!(caiv(&["list"], &none).status.code(), Some(2));
}

#[test]
fn a_directory_without_a_vendor_file_does_not_pass() {
    let dir = tempfile::tempdir().expect("temp dir");
    let out = caiv(&["check", "--json"], dir.path());
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(json(&out)["ok"], false);
}
