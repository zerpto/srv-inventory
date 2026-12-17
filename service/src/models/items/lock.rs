use loco_rs::prelude::*;

use super::{Column, Entity, Model};

impl Model {
    /// The tenant's items among `ids`, archived ones included, locked until
    /// the transaction ends and taken in id order so two transactions never
    /// wait on each other. Whatever changes an item's stock or average cost
    /// holds this lock first, so on-hand checks and cost folds of one item
    /// happen one after another. An id the tenant does not have is left out.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn lock_many_in_tenant<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        ids: Vec<Uuid>,
    ) -> Result<Vec<Self>, DbErr> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Id.is_in(ids))
            .order_by_asc(Column::Id)
            .lock_exclusive()
            .all(db)
            .await
    }
}
