//! Vendors of the `cai` family: the vendor declarations, their strict loader and argv-template
//! rules.
//!
//! A vendor declaration (`v/<vendor>.toml`) holds the access methods a vendor offers and the
//! models it serves. Kind and tier are requested by tools, never a model name; this crate only
//! parses and validates the declarations. It knows nothing of accounts, profiles or offers.

/// Quota window meter kinds (`week`, `five-hour`, `day`, `session`).
pub mod meter;
/// Vendor declarations: access methods, models, floors, and the strict loader.
pub mod vendor;

pub use meter::MeterKind;
pub use vendor::{
    Access, AccessPath, BriefVia, Model, OfferFloor, Vendor, expand_argv_model_and_file,
    load_vendors, validate_argv_template,
};
