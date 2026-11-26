use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::http::ids::ApiIds;

use crate::{http::ids::REGION, models::address};

/// A postal address (`Address` in the API contract). Fields without a value
/// are `null`, except `line1`, which the contract does not allow to be `null`
/// and so is left out.
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct Address {
    pub region_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub line1: Option<String>,
    pub line2: Option<String>,
    pub country: Option<String>,
    pub province: Option<String>,
    pub district: Option<String>,
    pub sub_district: Option<String>,
    pub village: Option<String>,
    pub postal_code: Option<String>,
}

impl From<address::Address> for Address {
    fn from(address: address::Address) -> Self {
        Self {
            region_id: address.region_id.map(|id| ApiIds::new(REGION).encode(&id)),
            line1: address.line1,
            line2: address.line2,
            country: address.country,
            province: address.province,
            district: address.district,
            sub_district: address.sub_district,
            village: address.village,
            postal_code: address.postal_code,
        }
    }
}
