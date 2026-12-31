//! Corpus test: load the real bundled vendor declarations through `caiv::load_vendors_strict`.

use std::collections::BTreeSet;
use std::path::PathBuf;

use caiv::{MeterKind, load_vendors_strict};

fn vendors_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("vendors")
}

#[test]
fn loads_real_vendor_corpus() {
    let dir = vendors_dir();
    let vendors = load_vendors_strict(&dir).expect("load bundled vendor corpus");

    let names: BTreeSet<String> = vendors.keys().cloned().collect();
    let expected: BTreeSet<String> = [
        "anthropic",
        "freellmapi",
        "google-pilot",
        "google",
        "local",
        "longcat",
        "modelscope",
        "openai",
        "opencode-go",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    assert_eq!(
        names, expected,
        "vendor set must match the nine bundled files"
    );

    let total_access: usize = vendors.values().map(|v| v.access.len()).sum();
    let total_models: usize = vendors.values().map(|v| v.models.len()).sum();
    assert_eq!(total_access, 17, "total access count");
    assert_eq!(total_models, 48, "total model count");

    // Per-vendor spot checks that catch silent truncation.
    let anthropic = vendors.get("anthropic").expect("anthropic present");
    assert_eq!(anthropic.access.len(), 3, "anthropic access count");
    assert_eq!(anthropic.models.len(), 3, "anthropic model count");

    let google = vendors.get("google").expect("google present");
    assert_eq!(google.access.len(), 2, "google access count");
    assert_eq!(google.models.len(), 23, "google model count");
    let google_floor_count: usize = google.models.iter().map(|m| m.floors.len()).sum();
    assert!(
        google_floor_count >= 1,
        "google must declare at least one [[models.floors]] entry"
    );
    // Confirm a floor parses to the expected meter kind (guards wire-form drift).
    let has_week_floor = google
        .models
        .iter()
        .flat_map(|m| m.floors.iter())
        .any(|f| f.meter == MeterKind::Week);
    assert!(has_week_floor, "google must have a week-meter floor");

    let freellmapi = vendors.get("freellmapi").expect("freellmapi present");
    let auto = freellmapi
        .models
        .iter()
        .find(|m| m.id == "auto")
        .expect("freellmapi auto model present");
    assert!(auto.is_routed_maker(), "freellmapi auto must be routed");

    // Each vendor that can be asked directly says so with an access that has no tools, and its
    // models name that one first: an order that needs no tools takes the first that fits.
    for name in ["freellmapi", "longcat", "modelscope", "opencode-go"] {
        let vendor = &vendors[name];
        for model in &vendor.models {
            let ways: Vec<bool> = model
                .access
                .iter()
                .map(|id| vendor.access.iter().find(|a| &a.id == id).unwrap().tools)
                .collect();
            assert_eq!(ways, [false, true], "{name} {}", model.id);
        }
    }

    // On a machine of one's own models are asked directly only: they are given no tools.
    let local = vendors.get("local").expect("local present");
    let ways: Vec<(&str, bool)> = local
        .access
        .iter()
        .map(|a| (a.id.as_str(), a.tools))
        .collect();
    assert_eq!(ways, [("claude-local-ask", false), ("cstt-order", false)]);

    // Every model access reference resolves (also enforced by validate(), asserted here
    // explicitly against the real loaded corpus).
    for (name, vendor) in &vendors {
        let access_ids: BTreeSet<&str> = vendor.access.iter().map(|a| a.id.as_str()).collect();
        for model in &vendor.models {
            for aid in &model.access {
                assert!(
                    access_ids.contains(aid.as_str()),
                    "vendor {name} model {} references unknown access {aid}",
                    model.id
                );
            }
        }
    }
}

/// Without its public name a model has no price and no other seller, and nobody would notice.
#[test]
fn every_model_has_its_public_name_but_for_the_routers() {
    let vendors = load_vendors_strict(&vendors_dir()).expect("load bundled vendor corpus");
    let nameless: BTreeSet<&str> = vendors
        .values()
        .flat_map(|vendor| &vendor.models)
        .filter(|model| model.listed_as.is_none() && !model.is_routed_maker())
        .map(|model| model.id.as_str())
        .collect();
    // No public list has these: Cohere's speech model (looked up on 2026-12-31), and the two that
    // Google hands on to models of its choice.
    let expected = [
        "cohere-transcribe-2.0-q8",
        "gemini-pro-orchestrator",
        "gemini-pro-orchestrator-neon",
    ];
    assert_eq!(nameless, BTreeSet::from(expected));
}
