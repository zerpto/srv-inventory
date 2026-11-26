use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::http::ids::ApiIds;

use super::address::Address;
use crate::{http::ids::WAREHOUSE, models::warehouses};

/// A place where stock is kept (`Warehouse` in the API contract).
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct Warehouse {
    pub id: String,
    pub code: String,
    pub name: String,
    /// Left out until an address has been set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub address: Option<Address>,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

impl From<&warehouses::Model> for Warehouse {
    fn from(warehouse: &warehouses::Model) -> Self {
        Self {
            id: ApiIds::new(WAREHOUSE).encode(&warehouse.id),
            code: warehouse.code.clone(),
            name: warehouse.name.clone(),
            address: warehouse.address().map(Address::from),
            status: warehouse.status.clone(),
            created_at: warehouse.created_at.with_timezone(&Utc),
        }
    }
}
