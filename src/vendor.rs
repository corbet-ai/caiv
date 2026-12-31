//! Vendor declarations: access methods, models, and meter floors strict-loaded from
//! `vendors/<vendor>.toml` files, with argv-template rules and the vendor half of validation.

use std::collections::{BTreeMap, HashSet};
use std::fmt;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use caio::MeterKind;

/// Access path letter from the signed `corbet-ai` table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AccessPath {
    /// Path `g`.
    G,
    /// Path `h`.
    H,
    /// Path `j`.
    J,
    /// Path `r`.
    R,
}

impl AccessPath {
    /// The lowercase wire name of this access path.
    pub fn as_str(self) -> &'static str {
        match self {
            AccessPath::G => "g",
            AccessPath::H => "h",
            AccessPath::J => "j",
            AccessPath::R => "r",
        }
    }
}

impl fmt::Display for AccessPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// How the brief is passed to a subprocess (never in argv).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BriefVia {
    /// The brief is passed on stdin.
    #[default]
    Stdin,
    /// The brief is passed as a file argument (`{brief_file}`).
    FileArg,
}

/// A kind of file a model can read besides text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InputKind {
    /// A picture.
    Image,
    /// A PDF, its pages as they look.
    Pdf,
    /// Sound.
    Audio,
    /// A film.
    Video,
}

impl InputKind {
    /// The lowercase wire name of this kind.
    pub fn as_str(self) -> &'static str {
        match self {
            InputKind::Image => "image",
            InputKind::Pdf => "pdf",
            InputKind::Audio => "audio",
            InputKind::Video => "video",
        }
    }
}

impl fmt::Display for InputKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Harness stdout format (stored as string to avoid a dependency cycle with `cai-h`).
fn default_output() -> String {
    "text".into()
}

fn default_true() -> bool {
    true
}

/// Minimum remaining percent on a meter required before an offer serves orders of `kind`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OfferFloor {
    /// Order kind (e.g. `"planning"`) or `"*"` for all kinds.
    pub kind: String,
    /// The meter this floor applies to.
    pub meter: MeterKind,
    /// Minimum remaining percent required on that meter.
    pub min_percent: f64,
}

/// One access method offered by a vendor (`vendors/<vendor>.toml`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Access {
    /// Access method id, unique within the vendor.
    pub id: String,
    /// Harness card id (`h/cards/<id>.toml`) that launches this access; defaults to the binary.
    #[serde(default)]
    pub harness: String,
    /// Signed-table access path letter for this method.
    pub path: AccessPath,
    /// Whether this access may use tools.
    #[serde(default = "default_true")]
    pub tools: bool,
    /// Harness stdout format (`text`, `claude-json`, `agy-json`, or `opencode-json`).
    #[serde(default = "default_output")]
    pub output: String,
    /// Timeout in seconds for a run through this access; left out where the harness card
    /// owns the launch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_secs: Option<u64>,
    /// Command template; `{model}`, `{brief_file}`, `{workdir}` and `{timeout_s}` are the
    /// only placeholders. Empty where the harness card owns the launch, or where nothing
    /// launches this access yet.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub argv: Vec<String>,
    /// How the brief reaches the subprocess (never in argv); stdin when `argv` is declared
    /// without it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brief_via: Option<BriefVia>,
    /// Endpoint for non-CLI access, if any.
    #[serde(default)]
    pub endpoint: String,
    /// Free-form note on this access method.
    #[serde(default)]
    pub note: String,
    /// Parallel lanes for offers through this access (declared per offer on the vendor);
    /// 0 = fall back to the model/account lane declaration, then unlimited.
    #[serde(default)]
    pub lanes: u32,
    /// Review-only access (Astra): never for builds, only reviewer orders. Pure data.
    #[serde(default)]
    pub review_only: bool,
    /// Declared cooldown in seconds when a quota refusal reports no reset time.
    #[serde(default)]
    pub retry_after_secs: Option<u64>,
    /// Meter floors required before this access serves matching order kinds.
    #[serde(default)]
    pub floors: Vec<OfferFloor>,
    /// Day the facts here were read, `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// Where they were read: an address or a command.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

/// One model offered by a vendor (`vendors/<vendor>.toml`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Model {
    /// Model id, unique within the vendor.
    pub id: String,
    /// Human-readable label; defaults to the id when empty.
    #[serde(default)]
    pub label: String,
    /// Maker of this model (or `routed`/`pool`/`unknown` when opaque).
    pub maker: String,
    /// The name of this model in the public lists (those `caii` reads), such as
    /// `anthropic/claude-opus-5-5`: by it its price and its other sellers are found. None for a
    /// router, which picks the model anew each time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listed_as: Option<String>,
    /// When a routed pool cannot guarantee one maker, declare `["any"]` (or explicit candidates).
    #[serde(default)]
    pub possible_makers: Vec<String>,
    /// Declared context window in tokens, if known.
    #[serde(default)]
    pub context_tokens: Option<u64>,
    /// What it reads besides text. Only what was seen to work through its accesses: a provider
    /// can drop a picture without a word, and the model then answers about nothing.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inputs: Vec<InputKind>,
    /// Access method ids that can serve this model, the one to prefer first.
    #[serde(default)]
    pub access: Vec<String>,
    /// Parallel lanes for offers of this model (declared per offer on the vendor).
    #[serde(default)]
    pub lanes: u32,
    /// Quota group this model draws against, if any.
    #[serde(default)]
    pub quota_group: Option<String>,
    /// Declared input price per million tokens, if any.
    #[serde(default)]
    pub price_input_per_mtok: Option<f64>,
    /// Declared output price per million tokens, if any.
    #[serde(default)]
    pub price_output_per_mtok: Option<f64>,
    /// Free-form note on this model.
    #[serde(default)]
    pub note: String,
    /// Declared cooldown in seconds when a quota refusal reports no reset time.
    #[serde(default)]
    pub retry_after_secs: Option<u64>,
    /// Meter floors required before this model serves matching order kinds.
    #[serde(default)]
    pub floors: Vec<OfferFloor>,
    /// Day the facts here were read, `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// Where they were read: an address or a command.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

impl Model {
    /// True when this model is routed/opaque and cannot prove a specific maker exclusion.
    pub fn is_routed_maker(&self) -> bool {
        matches!(
            self.maker.to_ascii_lowercase().as_str(),
            "routed" | "pool" | "unknown"
        ) || self
            .possible_makers
            .iter()
            .any(|m| m.eq_ignore_ascii_case("any") || m.eq_ignore_ascii_case("unknown"))
    }
}

/// Vendor declaration (`vendors/<vendor>.toml`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Vendor {
    /// Vendor name; set from the file stem by the loader, never from the file body.
    #[serde(skip)]
    pub name: String,
    /// Human-readable vendor title.
    pub title: String,
    /// Free-form notes on this vendor.
    #[serde(default)]
    pub notes: String,
    /// Access methods offered by this vendor.
    #[serde(default)]
    pub access: Vec<Access>,
    /// Models offered by this vendor.
    #[serde(default)]
    pub models: Vec<Model>,
    /// Day this file's facts were read, `YYYY-MM-DD`, for every entry that names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub as_of: Option<String>,
    /// Where they were read, for every entry that names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

/// Validate `argv` templates: `{brief}` is strictly forbidden (never put a brief in argv). Only
/// `{model}` and `{brief_file}` are allowed.
pub fn validate_argv_template(argv: &[String], brief_via: BriefVia, ctx: &str) -> Result<()> {
    let mut has_brief_file = false;
    for arg in argv {
        let mut rest = arg.as_str();
        while let Some(i) = rest.find('{') {
            let after = &rest[i + 1..];
            let Some(j) = after.find('}') else { break };
            let name = &after[..j];
            // `{{brief}}`: the placeholder starts at the inner brace, so look again from there.
            if name.contains('{') {
                rest = after;
                continue;
            }
            let word =
                !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
            if word {
                if name == "brief" {
                    bail!(
                        "{ctx}: forbidden placeholder {{brief}} in argv; pass brief via stdin or {{brief_file}}"
                    );
                }
                if name == "brief_file" {
                    has_brief_file = true;
                } else if !matches!(name, "model" | "workdir" | "timeout_s") {
                    bail!("{ctx}: unknown placeholder {{{name}}} in {arg:?}");
                }
            }
            rest = &after[j + 1..];
        }
    }
    if brief_via == BriefVia::FileArg && !has_brief_file {
        bail!("{ctx}: brief_via = \"file-arg\" requires {{brief_file}} in argv");
    }
    Ok(())
}

/// Single-pass expansion of `{model}` and `{brief_file}` (never brief contents).
pub fn expand_argv_model_and_file(
    argv: &[String],
    model: &str,
    brief_file: Option<&str>,
) -> Result<Vec<String>> {
    let mut out = Vec::with_capacity(argv.len());
    for arg in argv {
        let mut buf = String::with_capacity(arg.len());
        let mut rest = arg.as_str();
        while let Some(i) = rest.find('{') {
            buf.push_str(&rest[..i]);
            let after = &rest[i + 1..];
            if let Some(m) = after.strip_prefix("model}") {
                buf.push_str(model);
                rest = m;
            } else if let Some(bf) = after.strip_prefix("brief_file}") {
                match brief_file {
                    Some(path) => buf.push_str(path),
                    None => buf.push_str("{brief_file}"),
                }
                rest = bf;
            } else if after.starts_with("brief}") {
                bail!("forbidden placeholder {{brief}} in argv");
            } else {
                buf.push('{');
                rest = after;
            }
        }
        buf.push_str(rest);
        out.push(buf);
    }
    Ok(out)
}

/// Whether `text` is a calendar day written `YYYY-MM-DD`.
fn is_day(text: &str) -> bool {
    text.len() == 10
        && text
            .parse::<toml::value::Datetime>()
            .is_ok_and(|d| d.date.is_some() && d.time.is_none())
}

impl Vendor {
    /// What ages and is not dated: the prices, context sizes and reset times of this file
    /// that carry no `as_of` and `source`, their own or the file's. A notice, no error.
    pub fn undated(&self) -> usize {
        let stated = |v: &Option<String>| v.as_deref().is_some_and(|v| !v.trim().is_empty());
        let file = (stated(&self.as_of), stated(&self.source));
        let dated = |as_of: &Option<String>, source: &Option<String>| {
            (stated(as_of) || file.0) && (stated(source) || file.1)
        };
        let access: usize = self
            .access
            .iter()
            .filter(|a| !dated(&a.as_of, &a.source))
            .map(|a| usize::from(a.retry_after_secs.is_some()))
            .sum();
        let models: usize = self
            .models
            .iter()
            .filter(|m| !dated(&m.as_of, &m.source))
            .map(|m| {
                [
                    m.context_tokens.is_some(),
                    m.price_input_per_mtok.is_some(),
                    m.price_output_per_mtok.is_some(),
                    m.retry_after_secs.is_some(),
                ]
                .into_iter()
                .filter(|&declared| declared)
                .count()
            })
            .sum();
        access + models
    }

    /// Validate one vendor declaration on its own: unique access ids, known `output` values,
    /// argv-template rules, unique model ids, model-to-access references, and meter floors
    /// (non-empty kind, finite `min_percent` in `0..=100`). The floor-kind vocabulary
    /// cross-check stays with the caller, which owns the kind vocabulary.
    pub fn validate(&self) -> Result<()> {
        let validate_floor = |kind: &str, min_percent: f64, ctx: &str| -> Result<()> {
            if kind.trim().is_empty() {
                bail!("{ctx}: floor kind must not be empty");
            }
            if !min_percent.is_finite() || !(0.0..=100.0).contains(&min_percent) {
                bail!("{ctx}: floor min_percent {min_percent} must be finite in 0..=100");
            }
            Ok(())
        };

        let days = std::iter::once(&self.as_of)
            .chain(self.access.iter().map(|a| &a.as_of))
            .chain(self.models.iter().map(|m| &m.as_of));
        if let Some(day) = days.flatten().find(|day| !is_day(day)) {
            bail!(
                "vendor {}: as_of {day:?} is not a day, YYYY-MM-DD",
                self.name
            );
        }

        let mut access_ids = HashSet::new();
        for acc in &self.access {
            if !access_ids.insert(acc.id.as_str()) {
                bail!("vendor {}: duplicate access id {:?}", self.name, acc.id);
            }
            if !matches!(
                acc.output.as_str(),
                "text" | "claude-json" | "agy-json" | "opencode-json"
            ) {
                bail!(
                    "vendor {}: access {} has unknown output {:?}",
                    self.name,
                    acc.id,
                    acc.output
                );
            }
            if acc.timeout_secs == Some(0) {
                bail!(
                    "vendor {}: access {} declares timeout_secs = 0",
                    self.name,
                    acc.id
                );
            }
            if !acc.argv.is_empty() && acc.timeout_secs.is_none() {
                bail!(
                    "vendor {}: access {} declares argv without timeout_secs",
                    self.name,
                    acc.id
                );
            }
            // Without argv a harness card launches the access, with the card's own limit: a
            // limit written here would never apply. An endpoint is not launched by a card.
            if acc.argv.is_empty() && acc.endpoint.is_empty() && acc.timeout_secs.is_some() {
                bail!(
                    "vendor {}: access {} declares timeout_secs without argv",
                    self.name,
                    acc.id
                );
            }
            if acc.argv.is_empty() && acc.brief_via.is_some() {
                bail!(
                    "vendor {}: access {} declares brief_via without argv",
                    self.name,
                    acc.id
                );
            }
            if !acc.argv.is_empty() {
                validate_argv_template(
                    &acc.argv,
                    acc.brief_via.unwrap_or_default(),
                    &format!("vendor {} access {}", self.name, acc.id),
                )?;
            }
            for f in &acc.floors {
                validate_floor(
                    &f.kind,
                    f.min_percent,
                    &format!("vendor {} access {}", self.name, acc.id),
                )?;
            }
        }
        let mut model_ids = HashSet::new();
        for m in &self.models {
            if !model_ids.insert(m.id.as_str()) {
                bail!("vendor {}: duplicate model id {:?}", self.name, m.id);
            }
            for (field, price) in [
                ("price_input_per_mtok", m.price_input_per_mtok),
                ("price_output_per_mtok", m.price_output_per_mtok),
            ] {
                // A price below zero would pass any spending limit, and NaN compares with none.
                if let Some(p) = price.filter(|p| !p.is_finite() || *p < 0.0) {
                    bail!(
                        "vendor {}: model {}: {field} {p} must be finite and not negative",
                        self.name,
                        m.id
                    );
                }
            }
            for aid in &m.access {
                if !access_ids.contains(aid.as_str()) {
                    bail!(
                        "vendor {}: model {} references unknown access {:?}",
                        self.name,
                        m.id,
                        aid
                    );
                }
            }
            for f in &m.floors {
                validate_floor(
                    &f.kind,
                    f.min_percent,
                    &format!("vendor {} model {}", self.name, m.id),
                )?;
            }
        }
        Ok(())
    }
}

/// The declarations of this repository (`vendors/*.toml`), compiled in: name and text.
const BUILT_IN: &[(&str, &str)] = &[
    ("anthropic", include_str!("../vendors/anthropic.toml")),
    ("freellmapi", include_str!("../vendors/freellmapi.toml")),
    ("gemini-api", include_str!("../vendors/gemini-api.toml")),
    ("google", include_str!("../vendors/google.toml")),
    ("google-pilot", include_str!("../vendors/google-pilot.toml")),
    ("local", include_str!("../vendors/local.toml")),
    ("longcat", include_str!("../vendors/longcat.toml")),
    ("modelscope", include_str!("../vendors/modelscope.toml")),
    ("openai", include_str!("../vendors/openai.toml")),
    ("opencode-go", include_str!("../vendors/opencode-go.toml")),
];

/// The vendors of this repository, for a program that brings them along.
pub fn built_in_vendors() -> Result<BTreeMap<String, Vendor>> {
    let mut out = BTreeMap::new();
    for (name, text) in BUILT_IN {
        let file = format!("the built-in {name}.toml");
        let vendor = read_vendor(name, Path::new(&file), text, false)?;
        out.insert((*name).to_owned(), vendor);
    }
    Ok(out)
}

/// Load every vendor declaration in `dir`, keyed by file stem, validating each before insert.
pub fn load_vendors(dir: &Path) -> Result<BTreeMap<String, Vendor>> {
    load(dir, false)
}

/// As [`load_vendors`], refusing every unknown field: the check of the files' owner.
pub fn load_vendors_strict(dir: &Path) -> Result<BTreeMap<String, Vendor>> {
    load(dir, true)
}

fn load(dir: &Path, strict: bool) -> Result<BTreeMap<String, Vendor>> {
    let mut out = BTreeMap::new();
    for entry in std::fs::read_dir(dir).with_context(|| format!("cannot read {}", dir.display()))? {
        let path = entry?.path();
        if path.extension().and_then(|e| e.to_str()) != Some("toml") {
            continue;
        }
        let name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .context("vendor file stem")?;
        let text = std::fs::read_to_string(&path)?;
        let vendor = read_vendor(name, &path, &text, strict)?;
        out.insert(name.to_owned(), vendor);
    }
    Ok(out)
}

/// One declaration. `file` is what a complaint calls it.
fn read_vendor(name: &str, file: &Path, text: &str, strict: bool) -> Result<Vendor> {
    let mut vendor: Vendor = crate::read::parse(text)
        .with_context(|| format!("parse {}", file.display()))?
        .accept(file, strict)
        .map_err(anyhow::Error::msg)?;
    vendor.name = name.to_owned();
    vendor.validate()?;
    Ok(vendor)
}
