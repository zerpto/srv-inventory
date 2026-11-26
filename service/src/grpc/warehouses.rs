//! Serves `zerpto.inventory.v1.Warehouses`.

use std::time::SystemTime;

use sea_orm::DatabaseConnection;
use tonic::{Request, Response, Status};
use zerpto_proto::{
    common::v1::Address,
    inventory::v1::{
        warehouses_server::Warehouses, GetWarehouseRequest, GetWarehouseResponse, Warehouse,
        WarehouseStatus,
    },
};

use super::parse_id::parse_id;
use crate::models::{address, warehouses};

impl From<address::Address> for Address {
    fn from(address: address::Address) -> Self {
        Self {
            region_id: address.region_id.map(|id| id.to_string()),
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

/// The answer for a warehouse the tenant has.
fn found(warehouse: warehouses::Model) -> GetWarehouseResponse {
    let status = if warehouse.status == warehouses::WarehouseStatus::Archived.as_str() {
        WarehouseStatus::Archived
    } else {
        WarehouseStatus::Active
    };
    let address = warehouse.address().map(Address::from);
    GetWarehouseResponse {
        status: status.into(),
        warehouse: Some(Warehouse {
            warehouse_id: warehouse.id.to_string(),
            code: warehouse.code,
            name: warehouse.name,
            address,
            created_at: Some(SystemTime::from(warehouse.created_at).into()),
        }),
    }
}

/// The answer for a warehouse the tenant does not have.
fn not_found() -> GetWarehouseResponse {
    GetWarehouseResponse {
        status: WarehouseStatus::NotFound.into(),
        warehouse: None,
    }
}

/// An unknown or malformed id is a normal answer
/// (`WAREHOUSE_STATUS_NOT_FOUND`); only a failed query is a gRPC error status.
pub struct WarehousesService {
    db: DatabaseConnection,
}

impl WarehousesService {
    #[must_use]
    pub const fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[tonic::async_trait]
impl Warehouses for WarehousesService {
    async fn get_warehouse(
        &self,
        request: Request<GetWarehouseRequest>,
    ) -> Result<Response<GetWarehouseResponse>, Status> {
        let request = request.into_inner();
        let (Some(tenant_id), Some(id)) = (
            parse_id(&request.tenant_id),
            parse_id(&request.warehouse_id),
        ) else {
            return Ok(Response::new(not_found()));
        };
        let warehouse = warehouses::Model::find_in_tenant(&self.db, tenant_id, id)
            .await
            .map_err(|err| {
                tracing::error!(error = %err, "get_warehouse query failed");
                Status::internal("The warehouse could not be read.")
            })?;
        Ok(Response::new(warehouse.map_or_else(not_found, found)))
    }
}
