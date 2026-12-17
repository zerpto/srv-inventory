//! Serves `zerpto.inventory.v1.StockPostings`.

use sea_orm::DatabaseConnection;
use tonic::{Request, Response, Status};
use zerpto_core::helpers::format_amount;
use zerpto_proto::inventory::v1::{
    stock_postings_server::StockPostings, PostStockMovementsRequest, PostStockMovementsResponse,
    PostedStockMovement, StockPostingOutcome, StockShortage,
};

use super::read_posting::read_posting;
use crate::models::stock_postings::{self, PostingOutcome};

/// An answer with only its outcome set.
fn outcome(outcome: StockPostingOutcome) -> PostStockMovementsResponse {
    PostStockMovementsResponse {
        outcome: outcome.into(),
        ..Default::default()
    }
}

/// The model's outcome as the contract describes it; each detail list is set
/// only for its own outcome.
fn answer(posted: PostingOutcome) -> PostStockMovementsResponse {
    match posted {
        PostingOutcome::Posted(movements) => PostStockMovementsResponse {
            movements: movements
                .into_iter()
                .map(|movement| PostedStockMovement {
                    item_id: movement.item_id.to_string(),
                    quantity: movement.quantity,
                    unit_cost: movement.unit_cost,
                    value: movement.value,
                })
                .collect(),
            ..outcome(StockPostingOutcome::Posted)
        },
        PostingOutcome::InsufficientStock(shortages) => PostStockMovementsResponse {
            shortages: shortages
                .into_iter()
                .map(|shortage| StockShortage {
                    item_id: shortage.item_id.to_string(),
                    requested_quantity: format_amount(&shortage.requested),
                    on_hand_quantity: format_amount(&shortage.on_hand),
                })
                .collect(),
            ..outcome(StockPostingOutcome::InsufficientStock)
        },
        PostingOutcome::UnknownWarehouse => outcome(StockPostingOutcome::UnknownWarehouse),
        PostingOutcome::UnknownItem(ids) => PostStockMovementsResponse {
            unknown_item_ids: ids.iter().map(ToString::to_string).collect(),
            ..outcome(StockPostingOutcome::UnknownItem)
        },
        PostingOutcome::SourceConflict => outcome(StockPostingOutcome::SourceConflict),
    }
}

/// The `StockPostings` gRPC service.
///
/// A request that breaks a field rule is `INVALID_ARGUMENT`; every refusal is
/// a normal answer with its outcome; a failed query is `INTERNAL`, after
/// which the caller repeats the same request to learn whether it applied.
pub struct StockPostingsService {
    db: DatabaseConnection,
}

impl StockPostingsService {
    #[must_use]
    pub const fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[tonic::async_trait]
impl StockPostings for StockPostingsService {
    async fn post_stock_movements(
        &self,
        request: Request<PostStockMovementsRequest>,
    ) -> Result<Response<PostStockMovementsResponse>, Status> {
        let (tenant_id, posting) = read_posting(request.get_ref())?;
        let posted = stock_postings::Model::post(&self.db, tenant_id, posting)
            .await
            .map_err(|err| {
                tracing::error!(error = %err, "post_stock_movements failed");
                Status::internal("The stock movements could not be posted.")
            })?;
        Ok(Response::new(answer(posted)))
    }
}
