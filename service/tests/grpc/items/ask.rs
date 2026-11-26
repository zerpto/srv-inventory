use sea_orm::DatabaseConnection;
use tonic::{Request, Response, Status};
use zerpto_inventory::grpc::items::ItemsService;
use zerpto_proto::inventory::v1::{
    items_server::Items, BatchGetItemsRequest, BatchGetItemsResponse,
};

/// `BatchGetItems` as a caller sees it, without a network.
pub async fn ask(
    db: &DatabaseConnection,
    tenant: &str,
    items: &[String],
) -> Result<Response<BatchGetItemsResponse>, Status> {
    ItemsService::new(db.clone())
        .batch_get_items(Request::new(BatchGetItemsRequest {
            tenant_id: tenant.to_string(),
            item_ids: items.to_vec(),
        }))
        .await
}
