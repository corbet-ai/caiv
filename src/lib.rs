//! Vendors of the `cai` family: the vendor declarations, their loaders and argv-template
//! rules.
//!
//! A vendor declaration (`vendors/<vendor>.toml`) holds the access methods a vendor offers and the
//! models it serves. Kind and tier are requested by tools, never a model name; this crate only
//! parses and validates the declarations. It knows nothing of accounts, profiles or offers.

/// Reading data files other repositories own or read: unknown fields, schema numbers.
pub mod read;
/// Vendor declarations: access methods, models, floors, and their loaders.
pub mod vendor;

pub use caio::MeterKind;
pub use vendor::{
    Access, AccessPath, BriefVia, InputKind, Model, OfferFloor, Vendor, built_in_vendors,
    expand_argv_model_and_file, load_vendors, load_vendors_strict, validate_argv_template,
};
