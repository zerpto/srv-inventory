use loco_rs::prelude::*;
use serde::Deserialize;

/// This service's own part of the `settings:` block of `config/*.yaml`.
/// Shared parts (gRPC, events, storage) are
/// `zerpto_core::settings::CoreSettings`, read from the same block.
#[derive(Debug, Deserialize)]
pub struct Settings {
    /// The reference-data service's gRPC address (`REFERENCE_DATA_GRPC_URL`),
    /// asked to check a warehouse's address. Empty means it is not configured,
    /// and an address cannot be checked (the request fails with `503`).
    #[serde(default)]
    pub reference_data_url: String,
}

impl Settings {
    /// # Errors
    ///
    /// When the `settings:` block is missing or malformed.
    pub fn load(ctx: &AppContext) -> Result<Self> {
        ctx.config.settings()
    }
}
