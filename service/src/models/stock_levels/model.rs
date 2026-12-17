//! Reading and changing stock balances. Every query is scoped by tenant.
//! Ported from the monolith (`models/stock_levels.rs`).

use loco_rs::prelude::*;
use sea_orm::{prelude::Decimal, sea_query::OnConflict, Insert};

use crate::models::_entities::stock_levels::{ActiveModel, Column, Entity, Model};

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
    /// The statement that adds `quantity` (signed) to what `warehouse_id`
    /// holds of `item_id`, starting the balance if there is none.
    #[must_use]
    pub fn add_statement(
        tenant_id: Uuid,
        item_id: Uuid,
        warehouse_id: Uuid,
        quantity: Decimal,
    ) -> Insert<ActiveModel> {
        Entity::insert(ActiveModel {
            id: ActiveValue::set(Uuid::now_v7()),
            tenant_id: ActiveValue::set(tenant_id),
            item_id: ActiveValue::set(item_id),
            warehouse_id: ActiveValue::set(warehouse_id),
            quantity: ActiveValue::set(quantity),
            ..Default::default()
        })
        .on_conflict(
            OnConflict::columns([Column::TenantId, Column::ItemId, Column::WarehouseId])
                // Named by table: a bare `quantity` is ambiguous in Postgres
                // between the stored row and the one being inserted.
                // `ExprTrait` is called by path: in scope, its `eq` would
                // shadow `ColumnTrait::eq` (see `loco_rs::prelude`).
                .value(
                    Column::Quantity,
                    sea_orm::sea_query::ExprTrait::add(
                        Expr::col((Entity, Column::Quantity)),
                        quantity,
                    ),
                )
                .value(Column::UpdatedAt, Expr::current_timestamp())
                .to_owned(),
        )
    }

    /// Adds `quantity` (signed) to what `warehouse_id` holds of `item_id`,
    /// starting the balance if there is none. It does not check that enough
    /// is held: the caller does, with the item locked.
    ///
    /// # Errors
    ///
    /// When the update fails.
    pub async fn add<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        item_id: Uuid,
        warehouse_id: Uuid,
        quantity: Decimal,
    ) -> Result<(), DbErr> {
        Self::add_statement(tenant_id, item_id, warehouse_id, quantity)
            .exec(db)
            .await?;
        Ok(())
    }

    /// What `warehouse_id` holds of `item_id` now; zero if it has no balance.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn on_hand<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        item_id: Uuid,
        warehouse_id: Uuid,
    ) -> Result<Decimal, DbErr> {
        Ok(Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::ItemId.eq(item_id))
            .filter(Column::WarehouseId.eq(warehouse_id))
            .one(db)
            .await?
            .map_or(Decimal::ZERO, |level| level.quantity))
    }

    /// What the tenant holds of each of `item_ids`, summed over all
    /// warehouses. An item with no balance anywhere is left out.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn totals<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        item_ids: Vec<Uuid>,
    ) -> Result<Vec<(Uuid, Decimal)>, DbErr> {
        if item_ids.is_empty() {
            return Ok(Vec::new());
        }
        Entity::find()
            .select_only()
            .column(Column::ItemId)
            .column_as(Column::Quantity.sum(), "quantity")
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::ItemId.is_in(item_ids))
            .group_by(Column::ItemId)
            .into_tuple::<(Uuid, Decimal)>()
            .all(db)
            .await
    }
}
