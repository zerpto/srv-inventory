use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;
use zerpto_core::http::problem::Problem;

use super::address::AddressRequest;
use crate::models::{
    address::{Address, AddressInput},
    warehouses::{NewWarehouse, WarehouseChanges, WarehouseStatus},
};

/// The query of `GET /v1/inventory/warehouses`, besides paging.
#[derive(Debug, Deserialize)]
pub struct ListWarehousesQuery {
    pub status: Option<String>,
}

impl ListWarehousesQuery {
    /// The status to filter by, if one was asked for.
    ///
    /// # Errors
    ///
    /// `400 invalid_status` for anything but `active` or `archived`.
    pub fn into_domain(self) -> Result<Option<WarehouseStatus>, Problem> {
        self.status
            .map(|status| {
                WarehouseStatus::parse(&status).ok_or_else(|| {
                    Problem::bad_request(
                        "invalid_status",
                        "`status` must be `active` or `archived`.",
                    )
                    .field("status")
                })
            })
            .transpose()
    }
}

/// `POST /v1/inventory/warehouses` (`WarehouseInput` in the API contract).
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct CreateWarehouseRequest {
    #[validate(custom(function = "zerpto_core::validation::rules::code"))]
    pub code: String,
    #[validate(custom(function = "zerpto_core::validation::rules::name"))]
    pub name: String,
    #[validate(nested)]
    #[serde(default)]
    pub address: Option<AddressRequest>,
}

impl CreateWarehouseRequest {
    /// The code as it will be stored.
    #[must_use]
    pub fn trimmed_code(&self) -> &str {
        self.code.trim()
    }

    /// The address as typed, to be checked by reference-data before it is saved.
    #[must_use]
    pub fn address_input(&self) -> Option<AddressInput> {
        self.address.clone().map(AddressRequest::into_domain)
    }

    /// Trims the checked body. `address` is the one reference-data resolved
    /// from [`address_input`](Self::address_input).
    #[must_use]
    pub fn into_domain(self, address: Option<Address>) -> NewWarehouse {
        NewWarehouse {
            code: self.code.trim().to_string(),
            name: self.name.trim().to_string(),
            address,
        }
    }
}

/// `PATCH /v1/inventory/warehouses/{id}` (`WarehouseUpdate`): only the fields
/// sent change. The code cannot be changed.
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct UpdateWarehouseRequest {
    #[validate(custom(function = "zerpto_core::validation::rules::name"))]
    #[serde(default)]
    pub name: Option<String>,
    #[validate(nested)]
    #[serde(default)]
    pub address: Option<AddressRequest>,
}

impl UpdateWarehouseRequest {
    /// The address as typed, to be checked by reference-data before it is saved.
    #[must_use]
    pub fn address_input(&self) -> Option<AddressInput> {
        self.address.clone().map(AddressRequest::into_domain)
    }

    /// Trims the checked body. `address` is the one reference-data resolved
    /// from [`address_input`](Self::address_input).
    #[must_use]
    pub fn into_domain(self, address: Option<Address>) -> WarehouseChanges {
        WarehouseChanges {
            name: self.name.map(|name| name.trim().to_string()),
            address,
        }
    }
}
