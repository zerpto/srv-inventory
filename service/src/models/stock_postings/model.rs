//! Applying a source document's stock movements. Every query is scoped by
//! tenant.
//!
//! Ported from how the monolith posted goods receipts and deliveries
//! (`goods_receipts::try_confirm`, `deliveries::try_confirm`): a stocked line
//! of a receipt folds its cost into the item's average cost, then adds to the
//! warehouse; a delivery takes what each item needs over all its lines or
//! refuses with insufficient stock; every change is written to the ledger.
//! What the split changed: the document is fulfillment's, so it arrives as a
//! request; one movement is written per line (the contract answers per line);
//! a delivery is valued at the average cost, as the monolith's stocked income
//! lines were; and the request and answer are stored to apply a source once.
//!
//! Locking, in this order: the source's advisory lock (same-source calls run
//! one after the other), then the request's items in id order (`FOR UPDATE`),
//! under which every on-hand check and cost fold of an item happens.

use std::collections::HashMap;

use loco_rs::prelude::*;
use sea_orm::{prelude::Decimal, DatabaseTransaction};
use zerpto_core::helpers::format_amount;

use super::{
    format_cost, in_first_order::in_first_order, lock_source::lock_source, stored_line::StoredLine,
    NewPosting, PostedMovement, PostingLine, PostingOutcome, Shortage,
};
use crate::models::{
    _entities::stock_postings::{ActiveModel, Column, Entity, Model},
    items, stock_levels,
    stock_movements::{self, Movement},
    warehouses,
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

/// A stored value that cannot be read back: the row was written by this
/// service, so it is a bug, not a caller's mistake.
fn unreadable(err: &serde_json::Error) -> ModelError {
    tracing::error!(error = %err, "a stored stock posting cannot be read");
    ModelError::msg("a stored stock posting cannot be read")
}

impl Model {
    /// Applies the movements of `new` for the tenant, all of them or none, at
    /// most once per source. A source already applied answers its first
    /// answer when the request is the same, and `SourceConflict` otherwise.
    ///
    /// # Errors
    ///
    /// When a query fails; whether anything was applied is then unknown to
    /// the caller, who repeats the same request.
    pub async fn post(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        new: NewPosting,
    ) -> ModelResult<PostingOutcome> {
        let txn = db.begin().await?;
        lock_source(&txn, tenant_id, new.source, new.source_id).await?;
        let lines: Vec<StoredLine> = new.lines.iter().map(StoredLine::from).collect();
        if let Some(applied) = Self::find_source(&txn, tenant_id, &new).await? {
            txn.rollback().await?;
            return applied.replay(&new, &lines);
        }
        let outcome = Self::apply(&txn, tenant_id, &new, &lines).await?;
        if matches!(outcome, PostingOutcome::Posted(_)) {
            txn.commit().await?;
        } else {
            // A refusal records nothing, so the source can be posted later.
            txn.rollback().await?;
        }
        Ok(outcome)
    }

    /// The tenant's applied posting of the source of `new`.
    async fn find_source<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        new: &NewPosting,
    ) -> Result<Option<Self>, DbErr> {
        Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::SourceType.eq(new.source.source_type().as_str()))
            .filter(Column::SourceId.eq(new.source_id))
            .one(db)
            .await
    }

    /// The answer to a repeated call for this applied source: its first
    /// answer when the request is the same, however stock moved since.
    fn replay(&self, new: &NewPosting, lines: &[StoredLine]) -> ModelResult<PostingOutcome> {
        let stored: Vec<StoredLine> =
            serde_json::from_value(self.lines.clone()).map_err(|err| unreadable(&err))?;
        let (date, warehouse_id) = (new.date, new.warehouse_id);
        if self.posting_date != date || self.warehouse_id != warehouse_id || stored != lines {
            return Ok(PostingOutcome::SourceConflict);
        }
        let movements: Vec<PostedMovement> =
            serde_json::from_value(self.movements.clone()).map_err(|err| unreadable(&err))?;
        Ok(PostingOutcome::Posted(movements))
    }

    /// Checks and applies a source not applied yet, in `txn`. The caller
    /// commits only when the answer is `Posted`.
    async fn apply(
        txn: &DatabaseTransaction,
        tenant_id: Uuid,
        new: &NewPosting,
        lines: &[StoredLine],
    ) -> ModelResult<PostingOutcome> {
        // An archived warehouse is accepted: refusing it is the caller's job.
        if warehouses::Model::find_in_tenant(txn, tenant_id, new.warehouse_id)
            .await?
            .is_none()
        {
            return Ok(PostingOutcome::UnknownWarehouse);
        }

        let mut ids: Vec<Uuid> = new.lines.iter().map(|line| line.item_id).collect();
        ids.sort_unstable();
        ids.dedup();
        let held: HashMap<Uuid, items::Model> =
            items::Model::lock_many_in_tenant(txn, tenant_id, ids)
                .await?
                .into_iter()
                .map(|item| (item.id, item))
                .collect();
        let unknown = in_first_order(
            new.lines
                .iter()
                .map(|line| line.item_id)
                .filter(|id| !held.contains_key(id)),
        );
        if !unknown.is_empty() {
            return Ok(PostingOutcome::UnknownItem(unknown));
        }

        let shortages = Self::shortages(txn, tenant_id, new, &held).await?;
        if !shortages.is_empty() {
            return Ok(PostingOutcome::InsufficientStock(shortages));
        }

        let mut movements = Vec::with_capacity(new.lines.len());
        for line in &new.lines {
            let item = &held[&line.item_id];
            // Lines of items that are not stocked move nothing.
            if item.is_stocked {
                movements.push(Self::move_line(txn, tenant_id, new, line, item).await?);
            }
        }

        ActiveModel {
            tenant_id: ActiveValue::set(tenant_id),
            source_type: ActiveValue::set(new.source.source_type().as_str().to_string()),
            source_id: ActiveValue::set(new.source_id),
            posting_date: ActiveValue::set(new.date),
            warehouse_id: ActiveValue::set(new.warehouse_id),
            lines: ActiveValue::set(serde_json::to_value(lines).map_err(ModelError::wrap)?),
            movements: ActiveValue::set(
                serde_json::to_value(&movements).map_err(ModelError::wrap)?,
            ),
            ..Default::default()
        }
        .insert(txn)
        .await?;
        Ok(PostingOutcome::Posted(movements))
    }

    /// The stocked items a delivery takes more of than the warehouse holds,
    /// counted over all lines of each item, as the monolith's delivery did.
    /// Nothing for a goods receipt. Read with the items locked.
    async fn shortages(
        txn: &DatabaseTransaction,
        tenant_id: Uuid,
        new: &NewPosting,
        held: &HashMap<Uuid, items::Model>,
    ) -> Result<Vec<Shortage>, DbErr> {
        if new.source.adds_stock() {
            return Ok(Vec::new());
        }
        let mut taken: Vec<(Uuid, Decimal)> = Vec::new();
        for line in &new.lines {
            if !held[&line.item_id].is_stocked {
                continue;
            }
            match taken.iter_mut().find(|(id, _)| *id == line.item_id) {
                Some((_, total)) => *total -= line.quantity,
                None => taken.push((line.item_id, -line.quantity)),
            }
        }
        let mut shortages = Vec::new();
        for (item_id, requested) in taken {
            let on_hand =
                stock_levels::Model::on_hand(txn, tenant_id, item_id, new.warehouse_id).await?;
            if on_hand < requested {
                shortages.push(Shortage {
                    item_id,
                    requested,
                    on_hand,
                });
            }
        }
        Ok(shortages)
    }

    /// Applies one line of a stocked item: folds a receipt's cost into the
    /// average, changes the balance and writes the ledger.
    async fn move_line(
        txn: &DatabaseTransaction,
        tenant_id: Uuid,
        new: &NewPosting,
        line: &PostingLine,
        item: &items::Model,
    ) -> Result<PostedMovement, DbErr> {
        let unit_cost = if new.source.adds_stock() {
            // Folded over what is held before this line is added.
            if let Some(cost) = line.unit_cost {
                items::Model::receive_at_cost(txn, tenant_id, item.id, line.quantity, cost).await?;
            }
            line.unit_cost
        } else {
            // A delivery never changes the average, so the locked row still
            // holds it. An item with no cost yet shows none, as the
            // monolith's adjustments did.
            (item.average_cost > Decimal::ZERO).then_some(item.average_cost)
        };
        stock_levels::Model::add(txn, tenant_id, item.id, new.warehouse_id, line.quantity).await?;
        stock_movements::Model::record(
            txn,
            Movement {
                tenant_id,
                item_id: item.id,
                warehouse_id: new.warehouse_id,
                date: new.date,
                movement_type: new.source.movement_type(),
                quantity: line.quantity,
                source_type: new.source.source_type(),
                source_id: new.source_id,
                unit_cost,
            },
        )
        .await?;
        Ok(PostedMovement {
            item_id: item.id,
            quantity: format_amount(&line.quantity),
            unit_cost: unit_cost.as_ref().map(format_cost),
            // `format_amount` rounds half to even.
            value: unit_cost.map(|cost| format_amount(&(line.quantity * cost))),
        })
    }
}
