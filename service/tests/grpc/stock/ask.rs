use sea_orm::DatabaseConnection;
use tonic::{Request, Status};
use zerpto_inventory::grpc::stock::StockService;
use zerpto_proto::inventory::v1::{
    stock_server::Stock, BatchGetStockOnHandRequest, BatchGetStockOnHandResponse,
};

/// `BatchGetStockOnHand` as a caller sees it, without a network.
pub async fn ask(
    db: &DatabaseConnection,
    tenant: &str,
    items: &[String],
) -> Result<BatchGetStockOnHandResponse, Status> {
    StockService::new(db.clone())
        .batch_get_stock_on_hand(Request::new(BatchGetStockOnHandRequest {
            tenant_id: tenant.to_string(),
            item_ids: items.to_vec(),
        }))
        .await
        .map(tonic::Response::into_inner)
}
