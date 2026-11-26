use sea_orm::DatabaseConnection;
use tonic::Request;
use zerpto_inventory::grpc::warehouses::WarehousesService;
use zerpto_proto::inventory::v1::{
    warehouses_server::Warehouses, GetWarehouseRequest, GetWarehouseResponse,
};

/// `GetWarehouse` as a caller sees it, without a network.
pub async fn ask(db: &DatabaseConnection, tenant: &str, warehouse: &str) -> GetWarehouseResponse {
    WarehousesService::new(db.clone())
        .get_warehouse(Request::new(GetWarehouseRequest {
            tenant_id: tenant.to_string(),
            warehouse_id: warehouse.to_string(),
        }))
        .await
        .expect("a normal answer")
        .into_inner()
}
