//! Loader and validation tests over minimal vendor declarations.

use std::collections::BTreeMap;
use std::path::Path;

use caiv::{
    AccessPath, InputKind, MeterKind, Model, Vendor, built_in_vendors, expand_argv_model_and_file,
    load_vendors, load_vendors_strict,
};

fn minimal_vendor(title: &str) -> String {
    format!(
        "title = {title:?}\n\n[[access]]\nid = \"acc\"\npath = \"h\"\ntimeout_secs = 60\nargv = [\"run\", \"--model\", \"{{model}}\"]\n\n[[models]]\nid = \"m1\"\nmaker = \"acme\"\naccess = [\"acc\"]\n"
    )
}

fn write_vendors(dir: &Path, files: &[(&str, String)]) {
    for (stem, body) in files {
        std::fs::write(dir.join(format!("{stem}.toml")), body).expect("write vendor file");
    }
}

#[test]
fn loads_every_vendor_keyed_by_stem() {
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
    let body = "title = \"Bad argv\"\n\n[[access]]\nid = \"acc\"\npath = \"h\"\ntimeout_secs = 60\nargv = [\"run\", \"{brief}\"]\n\n[[models]]\nid = \"m1\"\nmaker = \"acme\"\naccess = [\"acc\"]\n";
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

#[test]
fn file_arg_requires_brief_file_and_rejects_unknown_placeholder() {
    let dir = tempfile::tempdir().expect("tempdir");
    let missing = "title = \"Missing brief_file\"\n\n[[access]]\nid = \"acc\"\npath = \"h\"\nbrief_via = \"file-arg\"\ntimeout_secs = 60\nargv = [\"run\", \"{model}\"]\n\n[[models]]\nid = \"m1\"\nmaker = \"acme\"\naccess = [\"acc\"]\n";
    write_vendors(dir.path(), &[("missing", missing.to_string())]);
    assert!(load_vendors(dir.path()).is_err());

    let unknown_dir = tempfile::tempdir().expect("tempdir");
    let unknown = "title = \"Unknown placeholder\"\n\n[[access]]\nid = \"acc\"\npath = \"h\"\ntimeout_secs = 60\nargv = [\"run\", \"{unknown_var}\"]\n\n[[models]]\nid = \"m1\"\nmaker = \"acme\"\naccess = [\"acc\"]\n";
    write_vendors(unknown_dir.path(), &[("unknown", unknown.to_string())]);
    let err = load_vendors(unknown_dir.path()).expect_err("unknown placeholder must fail");
    assert!(
        format!("{err:#}").contains("unknown placeholder"),
        "unexpected error: {err:#}"
    );

    let ok_dir = tempfile::tempdir().expect("tempdir");
    let valid = "title = \"File arg\"\n\n[[access]]\nid = \"acc\"\npath = \"h\"\nbrief_via = \"file-arg\"\ntimeout_secs = 60\nargv = [\"run\", \"{model}\", \"{brief_file}\", \"{workdir}\", \"{timeout_s}\"]\n\n[[models]]\nid = \"m1\"\nmaker = \"acme\"\naccess = [\"acc\"]\n";
    write_vendors(ok_dir.path(), &[("valid", valid.to_string())]);
    assert_eq!(load_vendors(ok_dir.path()).expect("valid load").len(), 1);
}

#[test]
fn model_floor_validation_and_non_toml_ignored() {
    for (stem, kind, pct) in [("neg", "*", -1.0_f64), ("empty", "  ", 25.0_f64)] {
        let dir = tempfile::tempdir().expect("tempdir");
        let body = format!(
            "title = \"Bad model floor\"\n\n[[access]]\nid = \"acc\"\npath = \"h\"\n\n[[models]]\nid = \"m1\"\nmaker = \"acme\"\naccess = [\"acc\"]\n\n[[models.floors]]\nkind = {kind:?}\nmeter = \"five-hour\"\nmin_percent = {pct}\n"
        );
        write_vendors(dir.path(), &[(stem, body)]);
        assert!(load_vendors(dir.path()).is_err());
    }

    let dir = tempfile::tempdir().expect("tempdir");
    write_vendors(dir.path(), &[("good", minimal_vendor("Good"))]);
    std::fs::write(dir.path().join("README.txt"), "ignored").expect("write txt");
    let loaded = load_vendors(dir.path()).expect("load ignores non-toml");
    assert_eq!(loaded.len(), 1);
    assert!(loaded.contains_key("good"));
}

#[test]
fn meter_kind_and_access_path_wire_forms() {
    #[derive(serde::Deserialize)]
    struct Wrap {
        meter: MeterKind,
        path: AccessPath,
    }
    for (raw, expected_meter) in [
        ("weekly", MeterKind::Week),
        ("5h", MeterKind::FiveHour),
        ("five_hour", MeterKind::FiveHour),
        ("five-hour-window", MeterKind::FiveHour),
        ("daily", MeterKind::Day),
        ("session", MeterKind::Session),
    ] {
        let parsed: Wrap =
            toml::from_str(&format!("meter = {raw:?}\npath = \"g\"\n")).expect("parse meter alias");
        assert_eq!(parsed.meter, expected_meter);
        assert_eq!(parsed.path, AccessPath::G);
        assert_eq!(parsed.path.to_string(), "g");
    }
    assert_eq!(MeterKind::FiveHour.to_string(), "five-hour");
}

/// Every form of output a harness card can name is known here too.
#[test]
fn the_forms_of_output_are_known() {
    let dir = tempfile::tempdir().expect("temp dir");
    for output in ["text", "claude-json", "agy-json", "opencode-json"] {
        let body = minimal_vendor("Forms").replacen(
            "path = \"h\"\n",
            &format!("path = \"h\"\noutput = \"{output}\"\n"),
            1,
        );
        write_vendors(dir.path(), &[("forms", body)]);
        let loaded = load_vendors(dir.path()).expect(output);
        assert_eq!(loaded["forms"].access[0].output, output);
    }
}

/// A harness card (`caih`) declares each launch. A second copy here is what readers are shown and
/// what never runs: each one had drifted from its card. The two that still stand have no launch
/// in the card of `claude`.
#[test]
fn the_built_in_vendors_are_those_of_the_repository() {
    let dir = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/vendors"));
    let files = load_vendors_strict(dir).expect("shipped vendors");
    let built_in = built_in_vendors().expect("built-in vendors");
    assert_eq!(format!("{built_in:?}"), format!("{files:?}"));
}

#[test]
fn a_launch_is_declared_by_the_harness_card_alone() {
    let shipped = load_vendors(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/vendors")))
        .expect("shipped vendors");
    let mut copies: Vec<&str> = shipped
        .values()
        .flat_map(|vendor| &vendor.access)
        .filter(|access| {
            !access.argv.is_empty() || access.brief_via.is_some() || access.output != "text"
        })
        .map(|access| access.id.as_str())
        .collect();
    copies.sort_unstable();
    assert_eq!(copies, ["claude-cli", "claude-completion"]);
}

#[test]
fn brief_via_without_argv_fails_load() {
    let dir = tempfile::tempdir().expect("temp dir");
    let body = "title = \"Card owns it\"\n\n[[access]]\nid = \"acc\"\npath = \"h\"\nbrief_via = \"stdin\"\n";
    write_vendors(dir.path(), &[("twice", body.to_string())]);
    assert!(load_vendors(dir.path()).is_err());
}

#[test]
fn a_launch_without_a_limit_or_with_none_at_all_fails_load() {
    let head = "title = \"t\"\n\n[[access]]\nid = \"acc\"\npath = \"h\"\n";
    for (access, ok) in [
        ("argv = [\"run\"]\n", false),
        ("argv = [\"run\"]\ntimeout_secs = 0\n", false),
        ("timeout_secs = 0\n", false),
        ("argv = [\"run\"]\ntimeout_secs = 1\n", true),
        ("timeout_secs = 1\n", false),
        (
            "endpoint = \"http://example.invalid\"\ntimeout_secs = 1\n",
            true,
        ),
    ] {
        let dir = tempfile::tempdir().expect("temp dir");
        write_vendors(dir.path(), &[("v", format!("{head}{access}"))]);
        assert_eq!(load_vendors(dir.path()).is_ok(), ok, "{access}");
    }
}

#[test]
fn a_price_or_limit_is_dated_by_its_entry_or_its_file() {
    let body = |file: &str, model: &str| {
        format!(
            "title = \"t\"\n{file}\n[[models]]\nid = \"m\"\nmaker = \"x\"\ncontext_tokens = 1\nprice_input_per_mtok = 1.0\n{model}"
        )
    };
    let dated = "as_of = \"2026-12-22\"\nsource = \"https://example.invalid/prices\"\n";
    for (file, model, undated) in [
        ("", "", 2),
        (dated, "", 0),
        ("", dated, 0),
        ("", "as_of = \"2026-12-22\"\n", 2),
        ("", "as_of = \"2026-12-22\"\nsource = \"\"\n", 2),
    ] {
        let dir = tempfile::tempdir().expect("temp dir");
        write_vendors(dir.path(), &[("v", body(file, model))]);
        let vendors = load_vendors(dir.path()).expect("loads");
        assert_eq!(vendors["v"].undated(), undated, "{file}{model}");
    }
    for bad in ["22.12.2026", "2026-13-01", "2026-12-22T10:00:00Z"] {
        let dir = tempfile::tempdir().expect("temp dir");
        write_vendors(
            dir.path(),
            &[("v", body(&format!("as_of = \"{bad}\"\n"), ""))],
        );
        assert!(load_vendors(dir.path()).is_err(), "{bad}");
    }
}

#[test]
fn an_added_field_is_passed_over_by_readers_and_refused_by_the_owner() {
    let base = "title = \"t\"\n[[access]]\nid = \"a\"\npath = \"h\"\n";
    let model = "[[models]]\nid = \"m\"\nmaker = \"x\"\n";
    let load = |head: &str, tail: &str| {
        let dir = tempfile::tempdir().expect("temp dir");
        write_vendors(dir.path(), &[("v", format!("{head}{base}{model}{tail}"))]);
        (load_vendors(dir.path()), load_vendors_strict(dir.path()))
    };
    for (head, tail) in [("", "added = 1\n"), ("added = 1\n", ""), ("", "[added]\n")] {
        let (read, owned) = load(head, tail);
        assert!(read.is_ok(), "{head}{tail}");
        let why = format!("{:#}", owned.expect_err(tail));
        assert!(
            why.contains("unknown field") && !why.contains("added"),
            "{why}"
        );
    }
    let (read, owned) = load("schema = 1\n", "");
    assert!(
        read.is_ok() && owned.is_ok(),
        "the schema this reader knows"
    );
    assert!(load("schema = 2\n", "").0.is_err(), "a newer meaning");
    assert!(load("schema = 0\n", "").0.is_err(), "no such schema");
    for binding in [
        "price_cached = 1.0",
        "zones = []",
        "review_only_for = 1",
        "deny = 1",
        "off = true",
        "Serves = []",
        "\"zone.max\" = 1",
        // Below an unknown name: a table, an array of tables, inline tables.
        "[policy]\nzones = [\"public\"]",
        "[[rules]]\nzone = \"private\"",
        "extra = { deny = [\"x\"] }",
        "limits.price = 1",
        "added = [{ a = 1 }, { b = { off = true } }]",
        "[added.more]\nserves = 1",
    ] {
        assert!(load("", &format!("{binding}\n")).0.is_err(), "{binding}");
    }
    for free in [
        "offset = 1",
        "[added]\nturned_off = 1\nconserves = [{ a = 1 }]",
    ] {
        assert!(load("", &format!("{free}\n")).0.is_ok(), "{free}");
    }
    // No part of a quoted name with a dot is printed.
    let (read, owned) = load("", "\"sk-ant.ABCDEF\" = 1\n");
    assert!(read.is_ok());
    let why = format!("{:#}", owned.expect_err("owner"));
    assert!(!why.contains("sk-ant") && !why.contains("ABCDEF"), "{why}");
}

#[test]
fn a_price_is_finite_and_not_negative() {
    for field in ["price_input_per_mtok", "price_output_per_mtok"] {
        for (value, ok) in [
            ("0.0", true),
            ("2.5", true),
            ("-1.0", false),
            ("inf", false),
            ("-inf", false),
            ("nan", false),
        ] {
            let dir = tempfile::tempdir().expect("tempdir");
            // The minimal file ends in its model table, so the price lands on the model.
            let body = format!("{}{field} = {value}\n", minimal_vendor("Priced"));
            write_vendors(dir.path(), &[("priced", body)]);
            let loaded = load_vendors(dir.path());
            assert_eq!(loaded.is_ok(), ok, "{field} = {value}: {loaded:?}");
        }
    }
}

#[test]
fn extra_braces_do_not_hide_a_placeholder() {
    for (arg, ok) in [
        ("{{brief}}", false),
        ("{x{brief}", false),
        ("{{unknown}}", false),
        ("{{model}}", true),
        (r#"{"a":{"b":1}}"#, true),
    ] {
        let argv = vec!["run".to_string(), arg.to_string()];
        let checked = caiv::validate_argv_template(&argv, caiv::BriefVia::Stdin, "test");
        assert_eq!(checked.is_ok(), ok, "{arg}: {checked:?}");
    }
}

#[test]
fn a_model_says_what_it_reads_besides_text() {
    let dir = tempfile::tempdir().expect("tempdir");
    let with = |inputs: &str| {
        minimal_vendor("Reads")
            .replace("maker = \"acme\"\n", &format!("maker = \"acme\"\n{inputs}"))
    };
    write_vendors(
        dir.path(),
        &[("reads", with("inputs = [\"image\", \"pdf\"]\n"))],
    );
    let loaded = load_vendors_strict(dir.path()).expect("known kinds");
    assert_eq!(
        loaded["reads"].models[0].inputs,
        [InputKind::Image, InputKind::Pdf]
    );
    write_vendors(dir.path(), &[("reads", with(""))]);
    assert!(
        load_vendors(dir.path()).unwrap()["reads"].models[0]
            .inputs
            .is_empty()
    );
    // A word nobody knows must not pass for "reads nothing": the model would be passed over.
    write_vendors(dir.path(), &[("reads", with("inputs = [\"picture\"]\n"))]);
    assert!(load_vendors(dir.path()).is_err());
}
