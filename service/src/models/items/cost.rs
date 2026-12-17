use loco_rs::prelude::*;
use sea_orm::{prelude::Decimal, DbBackend, Statement};

use super::Model;

impl Model {
    /// Folds `quantity` arriving at `unit_cost` into the item's moving
    /// average cost, over what the tenant's warehouses hold of it now. Call it
    /// before the quantity is added to a warehouse, with the item locked
    /// ([`Model::lock_many_in_tenant`]).
    ///
    /// Ported from the monolith (`items::Model::receive_at_cost`). One
    /// change: when nothing (or less than nothing) is held, the average
    /// becomes `unit_cost`. The monolith could not hold a negative quantity,
    /// and its formula divides by zero or turns meaningless there.
    ///
    /// # Errors
    ///
    /// When the update fails.
    pub async fn receive_at_cost<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        item_id: Uuid,
        quantity: Decimal,
        unit_cost: Decimal,
    ) -> Result<(), DbErr> {
        db.execute_raw(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "UPDATE items SET average_cost = CASE \
                 WHEN held.total <= 0 THEN ROUND($3, 4) \
                 ELSE ROUND((average_cost * held.total + $2 * $3) / (held.total + $2), 4) \
             END \
             FROM (SELECT COALESCE(SUM(quantity), 0) AS total \
                   FROM stock_levels WHERE tenant_id = $4 AND item_id = $1) AS held \
             WHERE items.tenant_id = $4 AND items.id = $1",
            [
                item_id.into(),
                quantity.into(),
                unit_cost.into(),
                tenant_id.into(),
            ],
        ))
        .await?;
        Ok(())
    }
}
