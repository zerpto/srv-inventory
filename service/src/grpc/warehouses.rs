//! Serves `zerpto.inventory.v1.Warehouses`.

use std::time::SystemTime;

use sea_orm::DatabaseConnection;
use tonic::{Request, Response, Status};
use zerpto_proto::{
    common::v1::Address,
    inventory::v1::{
        warehouses_server::Warehouses, BatchGetWarehousesRequest, BatchGetWarehousesResponse,
        GetWarehouseRequest, GetWarehouseResponse, Warehouse, WarehouseStatus,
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

/// The most warehouse ids one `BatchGetWarehouses` call may ask about.
const MAX_WAREHOUSE_IDS: usize = 100;

/// The warehouse as the contract describes it.
fn describe(warehouse: warehouses::Model) -> Warehouse {
    let address = warehouse.address().map(Address::from);
    Warehouse {
        warehouse_id: warehouse.id.to_string(),
        code: warehouse.code,
        name: warehouse.name,
        address,
        created_at: Some(SystemTime::from(warehouse.created_at).into()),
    }
}

/// The answer for a warehouse the tenant has.
fn found(warehouse: warehouses::Model) -> GetWarehouseResponse {
    let status = if warehouse.status == warehouses::WarehouseStatus::Archived.as_str() {
        WarehouseStatus::Archived
    } else {
        WarehouseStatus::Active
    };
    GetWarehouseResponse {
        status: status.into(),
        warehouse: Some(describe(warehouse)),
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

    async fn batch_get_warehouses(
        &self,
        request: Request<BatchGetWarehousesRequest>,
    ) -> Result<Response<BatchGetWarehousesResponse>, Status> {
        let request = request.into_inner();
        if request.warehouse_ids.len() > MAX_WAREHOUSE_IDS {
            return Err(Status::invalid_argument(
                "warehouse_ids must hold at most 100 ids",
            ));
        }
        let Some(tenant_id) = parse_id(&request.tenant_id) else {
            return Ok(Response::new(BatchGetWarehousesResponse {
                warehouses: Vec::new(),
            }));
        };
        let ids = request
            .warehouse_ids
            .iter()
            .filter_map(|id| parse_id(id))
            .collect();
        let found = warehouses::Model::find_many_in_tenant(&self.db, tenant_id, ids)
            .await
            .map_err(|err| {
                tracing::error!(error = %err, "batch_get_warehouses query failed");
                Status::internal("The warehouses could not be read.")
            })?;
        Ok(Response::new(BatchGetWarehousesResponse {
            warehouses: found.into_iter().map(describe).collect(),
        }))
    }
}
