//! Reading and changing warehouses. Every query is scoped by tenant.

use loco_rs::{model::query::PageResponse, prelude::*};
use sea_orm::SqlErr;

use super::{NewWarehouse, WarehouseChanges, WarehouseError, WarehouseStatus};
use crate::models::_entities::warehouses::{ActiveModel, Column, Entity, Model};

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
    /// The tenant's warehouse with this `id`, archived or not.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn find_in_tenant<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        id: Uuid,
    ) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Id.eq(id))
            .one(db)
            .await?)
    }

    /// The tenant's warehouses among `ids`, archived ones included. An id the
    /// tenant does not have is left out.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn find_many_in_tenant<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        ids: Vec<Uuid>,
    ) -> ModelResult<Vec<Self>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        Ok(Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Id.is_in(ids))
            .all(db)
            .await?)
    }

    /// A page of the tenant's warehouses by code, optionally only those with
    /// `status`.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn list_for_tenant(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        status: Option<WarehouseStatus>,
        pagination: &query::PaginationQuery,
    ) -> ModelResult<PageResponse<Self>> {
        let mut condition = Condition::all().add(Column::TenantId.eq(tenant_id));
        if let Some(status) = status {
            condition = condition.add(Column::Status.eq(status.as_str()));
        }
        query::paginate(
            db,
            Entity::find()
                .order_by_asc(Column::Code)
                .order_by_asc(Column::Id),
            Some(condition),
            pagination,
        )
        .await
        .map_err(ModelError::wrap)
    }

    /// Whether a warehouse of the tenant, archived ones included, uses `code`.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn code_taken(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        code: &str,
    ) -> ModelResult<bool> {
        Ok(Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Code.eq(code))
            .one(db)
            .await?
            .is_some())
    }

    /// Adds an empty, active warehouse. The unique index on
    /// `(tenant_id, code)` decides between requests that race for a code.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why the warehouse was refused; the outer error is a
    /// failed query.
    pub async fn create_in_tenant(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        new: NewWarehouse,
    ) -> ModelResult<std::result::Result<Self, WarehouseError>> {
        let mut warehouse = ActiveModel {
            tenant_id: ActiveValue::set(tenant_id),
            code: ActiveValue::set(new.code),
            name: ActiveValue::set(new.name),
            status: ActiveValue::set(WarehouseStatus::Active.as_str().to_string()),
            ..Default::default()
        };
        if let Some(address) = new.address {
            warehouse.set_address(address);
        }
        match warehouse.insert(db).await {
            Ok(warehouse) => Ok(Ok(warehouse)),
            Err(err) if matches!(err.sql_err(), Some(SqlErr::UniqueConstraintViolation(_))) => {
                Ok(Err(WarehouseError::CodeTaken))
            }
            Err(err) => Err(err.into()),
        }
    }

    /// Applies `changes`.
    ///
    /// # Errors
    ///
    /// When the update fails.
    pub async fn apply(
        self,
        db: &DatabaseConnection,
        changes: WarehouseChanges,
    ) -> ModelResult<Self> {
        let mut warehouse = self.into_active_model();
        if let Some(address) = changes.address {
            warehouse.set_address(address);
        }
        if let Some(name) = changes.name {
            warehouse.name = ActiveValue::set(name);
        }
        Ok(warehouse.update(db).await?)
    }

    /// Archives the warehouse; archiving twice changes nothing.
    ///
    /// Stock is not ported yet, so this does not check that the warehouse is
    /// empty (`warehouse_not_empty` in the API contract).
    ///
    /// # Errors
    ///
    /// When the update fails.
    pub async fn archive(self, db: &DatabaseConnection) -> ModelResult<Self> {
        if self.status == WarehouseStatus::Archived.as_str() {
            return Ok(self);
        }
        let mut warehouse = self.into_active_model();
        warehouse.status = ActiveValue::set(WarehouseStatus::Archived.as_str().to_string());
        Ok(warehouse.update(db).await?)
    }
}
