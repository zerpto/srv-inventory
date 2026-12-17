use sea_orm::DatabaseConnection;
use tonic::{Request, Status};
use uuid::Uuid;
use zerpto_inventory::grpc::stock_postings::StockPostingsService;
use zerpto_proto::inventory::v1::{
    stock_postings_server::StockPostings, PostStockMovementsRequest, PostStockMovementsResponse,
    StockMovementLine, StockSourceType,
};

/// A line as fulfillment sends it.
pub fn line(item: Uuid, quantity: &str, unit_cost: Option<&str>) -> StockMovementLine {
    StockMovementLine {
        item_id: item.to_string(),
        quantity: quantity.to_string(),
        unit_cost: unit_cost.map(str::to_string),
    }
}

/// A request for `source` dated 2026-10-17.
pub fn request(
    tenant: Uuid,
    source_type: StockSourceType,
    source: Uuid,
    warehouse: Uuid,
    lines: Vec<StockMovementLine>,
) -> PostStockMovementsRequest {
    PostStockMovementsRequest {
        tenant_id: tenant.to_string(),
        source_type: source_type.into(),
        source_id: source.to_string(),
        date: "2026-10-17".to_string(),
        warehouse_id: warehouse.to_string(),
        lines,
    }
}

/// `PostStockMovements` as a caller sees it, without a network.
pub async fn post(
    db: &DatabaseConnection,
    request: PostStockMovementsRequest,
) -> Result<PostStockMovementsResponse, Status> {
    StockPostingsService::new(db.clone())
        .post_stock_movements(Request::new(request))
        .await
        .map(tonic::Response::into_inner)
}
