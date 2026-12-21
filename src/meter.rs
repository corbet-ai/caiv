//! Quota window meter kind.
//!
//! Deliberate deviation from the original `cai-o` location: `OfferFloor.meter` was
//! `cai_o::MeterKind`, which would drag `corbet-ai/caio` (still in `cai/o/`) into this crate.
//! `caiv` therefore carries its own identical `MeterKind` enum below (same variants, same serde
//! `kebab-case` names and aliases, same `as_str`/`Display`). The TOML/JSON wire form is
//! unchanged. `cai-m`'s switch slice maps the two enums with a single `From` impl.

use std::fmt;

use serde::{Deserialize, Serialize};

/// Closed set of recognized quota window meter kinds (never stores raw observer labels).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MeterKind {
    /// Weekly meter.
    #[serde(alias = "weekly")]
    Week,
    /// Five-hour meter.
    #[serde(alias = "5h", alias = "five_hour", alias = "five-hour-window")]
    FiveHour,
    /// Daily meter.
    #[serde(alias = "daily")]
    Day,
    /// Session meter.
    #[serde(alias = "session")]
    Session,
}

impl MeterKind {
    /// The kebab-case wire name of this meter kind.
    pub fn as_str(self) -> &'static str {
        match self {
            MeterKind::Week => "week",
            MeterKind::FiveHour => "five-hour",
            MeterKind::Day => "day",
            MeterKind::Session => "session",
        }
    }
}

impl fmt::Display for MeterKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
