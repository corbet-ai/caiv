//! Loader and validation tests over minimal vendor declarations.

use std::collections::BTreeMap;
use std::path::Path;

use caiv::{Model, Vendor, expand_argv_model_and_file, load_vendors};

fn minimal_vendor(title: &str) -> String {
    format!(
        "title = {title:?}\n\n[[access]]\nid = \"acc\"\npath = \"h\"\nargv = [\"run\", \"--model\", \"{{model}}\"]\n\n[[models]]\nid = \"m1\"\nmaker = \"acme\"\naccess = [\"acc\"]\n"
    )
}

fn write_vendors(dir: &Path, files: &[(&str, String)]) {
    for (stem, body) in files {
        std::fs::write(dir.join(format!("{stem}.toml")), body).expect("write vendor file");
    }
}

#[test]
fn loads_nine_vendors_keyed_by_stem() {
    let dir = tempfile::tempdir().expect("tempdir");
    let stems = [
        "anthropic",
        "freellmapi",
        "google-pilot",
        "google",
        "local",
        "longcat",
        "modelscope",
        "openai",
        "opencode-go",
    ];
    let files: Vec<(String, String)> = stems
        .iter()
        .map(|s| (s.to_string(), minimal_vendor(&format!("Vendor {s}"))))
        .collect();
    let refs: Vec<(&str, String)> = files.iter().map(|(s, b)| (s.as_str(), b.clone())).collect();
    write_vendors(dir.path(), &refs);
    let loaded: BTreeMap<String, Vendor> = load_vendors(dir.path()).expect("load vendors");
    assert_eq!(loaded.len(), 9);
    for stem in stems {
        let v = loaded.get(stem).expect("vendor keyed by file stem");
        assert_eq!(v.name, stem);
        assert_eq!(v.access.len(), 1);
        assert_eq!(v.models.len(), 1);
    }
}

#[test]
fn duplicate_access_id_fails_load() {
    let dir = tempfile::tempdir().expect("tempdir");
    let body = "title = \"Dup access\"\n\n[[access]]\nid = \"acc\"\npath = \"h\"\n\n[[access]]\nid = \"acc\"\npath = \"g\"\n\n[[models]]\nid = \"m1\"\nmaker = \"acme\"\naccess = [\"acc\"]\n";
    write_vendors(dir.path(), &[("dup", body.to_string())]);
    assert!(load_vendors(dir.path()).is_err());
}

#[test]
fn duplicate_model_id_fails_load() {
    let dir = tempfile::tempdir().expect("tempdir");
    let body = "title = \"Dup model\"\n\n[[access]]\nid = \"acc\"\npath = \"h\"\n\n[[models]]\nid = \"m1\"\nmaker = \"acme\"\naccess = [\"acc\"]\n\n[[models]]\nid = \"m1\"\nmaker = \"acme\"\naccess = [\"acc\"]\n";
    write_vendors(dir.path(), &[("dup", body.to_string())]);
    assert!(load_vendors(dir.path()).is_err());
}

#[test]
fn unknown_model_access_reference_fails_load() {
    let dir = tempfile::tempdir().expect("tempdir");
    let body = "title = \"Bad ref\"\n\n[[access]]\nid = \"acc\"\npath = \"h\"\n\n[[models]]\nid = \"m1\"\nmaker = \"acme\"\naccess = [\"missing\"]\n";
    write_vendors(dir.path(), &[("badref", body.to_string())]);
    assert!(load_vendors(dir.path()).is_err());
}

#[test]
fn unknown_output_fails_load() {
    let dir = tempfile::tempdir().expect("tempdir");
    let body = "title = \"Bad output\"\n\n[[access]]\nid = \"acc\"\npath = \"h\"\noutput = \"yaml\"\n\n[[models]]\nid = \"m1\"\nmaker = \"acme\"\naccess = [\"acc\"]\n";
    write_vendors(dir.path(), &[("badout", body.to_string())]);
    assert!(load_vendors(dir.path()).is_err());
}

#[test]
fn brief_placeholder_in_argv_fails_load() {
    let dir = tempfile::tempdir().expect("tempdir");
    let body = "title = \"Bad argv\"\n\n[[access]]\nid = \"acc\"\npath = \"h\"\nargv = [\"run\", \"{brief}\"]\n\n[[models]]\nid = \"m1\"\nmaker = \"acme\"\naccess = [\"acc\"]\n";
    write_vendors(dir.path(), &[("badargv", body.to_string())]);
    assert!(load_vendors(dir.path()).is_err());
}

#[test]
fn routed_maker_detection() {
    let routed: Model = toml::from_str(
        "id = \"m1\"\nmaker = \"routed\"\npossible_makers = [\"any\"]\naccess = [\"acc\"]\n",
    )
    .expect("parse model");
    assert!(routed.is_routed_maker());
    let plain: Model =
        toml::from_str("id = \"m2\"\nmaker = \"acme\"\naccess = [\"acc\"]\n").expect("parse model");
    assert!(!plain.is_routed_maker());
}

#[test]
fn expand_argv_expands_model_and_file_and_refuses_brief() {
    let argv = vec![
        "run".to_string(),
        "--model".to_string(),
        "{model}".to_string(),
        "{brief_file}".to_string(),
    ];
    let out = expand_argv_model_and_file(&argv, "m1", Some("/tmp/brief.md")).expect("expand");
    assert_eq!(out, vec!["run", "--model", "m1", "/tmp/brief.md"]);
    let bad = vec!["run".to_string(), "{brief}".to_string()];
    assert!(expand_argv_model_and_file(&bad, "m1", None).is_err());
}

#[test]
fn bad_floor_min_percent_fails_validation() {
    let dir = tempfile::tempdir().expect("tempdir");
    let body = "title = \"Bad floor\"\n\n[[access]]\nid = \"acc\"\npath = \"h\"\n\n[[access.floors]]\nkind = \"planning\"\nmeter = \"week\"\nmin_percent = 101.0\n\n[[models]]\nid = \"m1\"\nmaker = \"acme\"\naccess = [\"acc\"]\n";
    write_vendors(dir.path(), &[("badfloor", body.to_string())]);
    assert!(load_vendors(dir.path()).is_err());
}

#[test]
fn empty_floor_kind_fails_validation() {
    let dir = tempfile::tempdir().expect("tempdir");
    let body = "title = \"Empty floor kind\"\n\n[[access]]\nid = \"acc\"\npath = \"h\"\n\n[[access.floors]]\nkind = \"\"\nmeter = \"week\"\nmin_percent = 10.0\n\n[[models]]\nid = \"m1\"\nmaker = \"acme\"\naccess = [\"acc\"]\n";
    write_vendors(dir.path(), &[("emptyfloor", body.to_string())]);
    assert!(load_vendors(dir.path()).is_err());
}
