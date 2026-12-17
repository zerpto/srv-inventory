//! Serves `zerpto.inventory.v1.Stock`.

use sea_orm::DatabaseConnection;
use tonic::{Request, Response, Status};
use zerpto_core::helpers::format_amount;
use zerpto_proto::inventory::v1::{
    stock_server::Stock, BatchGetStockOnHandRequest, BatchGetStockOnHandResponse, StockOnHand,
};

use super::parse_id::parse_id;
use crate::models::stock_levels;

/// The most ids one request may ask about.
const MAX_ITEM_IDS: usize = 500;

/// An unknown or malformed id, or an item with no stock, is left out of the
/// answer (it counts as zero). A request for more than 500 ids is
/// `INVALID_ARGUMENT`; a failed query is `INTERNAL`.
pub struct StockService {
    db: DatabaseConnection,
}

impl StockService {
    #[must_use]
    pub const fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[tonic::async_trait]
impl Stock for StockService {
    async fn batch_get_stock_on_hand(
        &self,
        request: Request<BatchGetStockOnHandRequest>,
    ) -> Result<Response<BatchGetStockOnHandResponse>, Status> {
        let request = request.into_inner();
        if request.item_ids.len() > MAX_ITEM_IDS {
            return Err(Status::invalid_argument(
                "item_ids must hold at most 500 ids",
            ));
        }
        let Some(tenant_id) = parse_id(&request.tenant_id) else {
            return Ok(Response::new(BatchGetStockOnHandResponse {
                stock: Vec::new(),
            }));
        };
        let ids = request
            .item_ids
            .iter()
            .filter_map(|id| parse_id(id))
            .collect();
        let totals = stock_levels::Model::totals(&self.db, tenant_id, ids)
            .await
            .map_err(|err| {
                tracing::error!(error = %err, "batch_get_stock_on_hand query failed");
                Status::internal("The stock could not be read.")
            })?;
        Ok(Response::new(BatchGetStockOnHandResponse {
            stock: totals
                .into_iter()
                .map(|(item_id, quantity)| StockOnHand {
                    item_id: item_id.to_string(),
                    quantity: format_amount(&quantity),
                })
                .collect(),
        }))
    }
}
