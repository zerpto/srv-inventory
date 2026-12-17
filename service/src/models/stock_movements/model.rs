//! Writing the ledger. Ported from the monolith (`models/stock_movements.rs`).

use loco_rs::prelude::*;

use super::Movement;
use crate::models::{
    _entities::stock_movements::{ActiveModel, Model},
    stock_levels,
};

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {
    async fn before_save<C>(mut self, _db: &C, insert: bool) -> std::result::Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        if insert && self.id.is_not_set() {
            self.id = ActiveValue::Set(Uuid::now_v7());
        }
        if !insert && self.updated_at.is_unchanged() {
            self.updated_at = ActiveValue::Set(chrono::Utc::now().into());
        }
        Ok(self)
    }
}

impl Model {
    /// Writes `movement` to the ledger, with the quantity the warehouse holds
    /// now. Call it in the transaction that updated the balance, after the
    /// update.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub async fn record<C: ConnectionTrait>(db: &C, movement: Movement) -> Result<Self, DbErr> {
        let running = stock_levels::Model::on_hand(
            db,
            movement.tenant_id,
            movement.item_id,
            movement.warehouse_id,
        )
        .await?;
        ActiveModel {
            tenant_id: ActiveValue::set(movement.tenant_id),
            item_id: ActiveValue::set(movement.item_id),
            warehouse_id: ActiveValue::set(movement.warehouse_id),
            movement_date: ActiveValue::set(movement.date),
            movement_type: ActiveValue::set(movement.movement_type.as_str().to_string()),
            quantity: ActiveValue::set(movement.quantity),
            running_quantity: ActiveValue::set(running),
            unit_cost: ActiveValue::set(movement.unit_cost),
            source_type: ActiveValue::set(movement.source_type.as_str().to_string()),
            source_id: ActiveValue::set(movement.source_id),
            ..Default::default()
        }
        .insert(db)
        .await
    }
}
