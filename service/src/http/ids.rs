//! The API id prefixes this service reads and writes.
//!
//! `zerpto-core` registers none: a prefix belongs to the owning service, and
//! the list of all prefixes (checked for collisions across services) is kept in
//! the `contract.openapi` project. Encode and parse with
//! `zerpto_core::http::ids::ApiIds::new(PREFIX)`.

/// A tenant, owned by IAM. Inventory only reads it from the token.
pub const TENANT: &str = "ten";
/// A region, owned by reference-data.
pub const REGION: &str = "reg";
/// A warehouse.
pub const WAREHOUSE: &str = "whs";
/// An item of the catalogue.
pub const ITEM: &str = "itm";
/// An account, owned by accounting. Items store it without looking it up.
pub const ACCOUNT: &str = "acc";
