use sea_orm::DatabaseConnection;
use tonic::{Request, Response, Status};
use zerpto_inventory::grpc::warehouses::WarehousesService;
use zerpto_proto::inventory::v1::{
    warehouses_server::Warehouses, BatchGetWarehousesRequest, BatchGetWarehousesResponse,
};

/// `BatchGetWarehouses` as a caller sees it, without a network.
pub async fn ask_many(
    db: &DatabaseConnection,
    tenant: &str,
    warehouses: &[String],
) -> Result<Response<BatchGetWarehousesResponse>, Status> {
    WarehousesService::new(db.clone())
        .batch_get_warehouses(Request::new(BatchGetWarehousesRequest {
            tenant_id: tenant.to_string(),
            warehouse_ids: warehouses.to_vec(),
        }))
        .await
}
