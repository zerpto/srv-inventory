//! Reading and changing items. Every query is scoped by tenant.

use std::collections::HashSet;

use loco_rs::{model::query::PageResponse, prelude::*};
use sea_orm::sea_query::{Expr, ExprTrait, Func};
use zerpto_core::http::nullable::Nullable;

use super::{
    failure::Failure, fields::Fields, AltUnit, Filter, ItemChanges, ItemError, ItemStatus,
    ItemType, NewItem, NewUnit, Price, Sort, SortField,
};
use crate::models::{
    _entities::items::{ActiveModel, Column, Entity, Model},
    warehouses::{self, WarehouseStatus},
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

/// The default warehouse an item names: it must exist in the tenant and be
/// active.
async fn default_warehouse<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    id: Option<Uuid>,
) -> std::result::Result<Option<Uuid>, Failure> {
    let Some(id) = id else { return Ok(None) };
    warehouses::Model::find_in_tenant(db, tenant_id, id)
        .await?
        .filter(|warehouse| warehouse.status == WarehouseStatus::Active.as_str())
        .map(|warehouse| Some(warehouse.id))
        .ok_or_else(|| ItemError::UnknownWarehouse.into())
}

fn alt_units(
    base_currency: Option<&str>,
    units: Vec<NewUnit>,
) -> std::result::Result<Vec<AltUnit>, ItemError> {
    units
        .into_iter()
        .map(|unit| AltUnit::in_currency(base_currency, unit))
        .collect()
}

impl Model {
    /// The alternative units, in the order they were given.
    #[must_use]
    pub fn alt_units(&self) -> Vec<AltUnit> {
        serde_json::from_value(self.units.clone()).unwrap_or_default()
    }

    /// The tenant's item with this `id`, archived or not.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn find_in_tenant(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        id: Uuid,
    ) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Id.eq(id))
            .one(db)
            .await?)
    }

    /// The tenant's items among `ids`, archived ones included, in no
    /// particular order. An id the tenant does not have is left out.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn find_many_in_tenant(
        db: &DatabaseConnection,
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

    /// A page of the tenant's items, archived ones included unless filtered
    /// out.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn list_for_tenant(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        filter: &Filter,
        sort: Sort,
        pagination: &query::PaginationQuery,
    ) -> ModelResult<PageResponse<Self>> {
        let mut condition = Condition::all().add(Column::TenantId.eq(tenant_id));
        if let Some(status) = filter.status {
            condition = condition.add(Column::Status.eq(status.as_str()));
        }
        if let Some(item_type) = filter.item_type {
            condition = condition.add(Column::ItemType.eq(item_type.as_str()));
        }
        if let Some(is_stocked) = filter.is_stocked {
            condition = condition.add(Column::IsStocked.eq(is_stocked));
        }
        if let Some(q) = filter.q.as_deref().map(str::trim).filter(|q| !q.is_empty()) {
            let pattern = format!("%{}%", q.to_lowercase());
            condition = condition.add(
                Condition::any()
                    .add(Expr::expr(Func::lower(Expr::col(Column::Sku))).like(pattern.clone()))
                    .add(Expr::expr(Func::lower(Expr::col(Column::Name))).like(pattern)),
            );
        }
        if let Some(after) = filter.created_after {
            condition = condition.add(Column::CreatedAt.gt(after.fixed_offset()));
        }
        if let Some(before) = filter.created_before {
            condition = condition.add(Column::CreatedAt.lt(before.fixed_offset()));
        }
        let column = match sort.field {
            SortField::Sku => Column::Sku,
            SortField::Name => Column::Name,
            SortField::CreatedAt => Column::CreatedAt,
        };
        let order = if sort.descending {
            Order::Desc
        } else {
            Order::Asc
        };
        // `id` breaks ties so pages never overlap.
        let select = Entity::find()
            .order_by(column, order.clone())
            .order_by(Column::Id, order);
        query::paginate(db, select, Some(condition), pagination)
            .await
            .map_err(ModelError::wrap)
    }

    /// Whether another item of the tenant already uses this SKU.
    async fn sku_taken<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        sku: &str,
        except: Option<Uuid>,
    ) -> std::result::Result<bool, DbErr> {
        let mut query = Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Sku.eq(sku));
        if let Some(id) = except {
            query = query.filter(Column::Id.ne(id));
        }
        Ok(query.one(db).await?.is_some())
    }

    /// Checks what no single field can: only goods are stocked, the units do
    /// not repeat the base unit or each other, and the SKU is free.
    async fn check<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        fields: &Fields,
        except: Option<Uuid>,
    ) -> std::result::Result<(), Failure> {
        if fields.is_stocked && fields.item_type == ItemType::Service {
            return Err(ItemError::StockRequiresGoods.into());
        }
        let mut seen = HashSet::from([fields.unit.to_lowercase()]);
        if fields
            .units
            .iter()
            .any(|unit| !seen.insert(unit.unit.to_lowercase()))
        {
            return Err(ItemError::InvalidUnits.into());
        }
        if Self::sku_taken(db, tenant_id, &fields.sku, except).await? {
            return Err(ItemError::SkuTaken.into());
        }
        Ok(())
    }

    /// Adds an active item to the tenant's catalogue. `base_currency` is the
    /// tenant's, as IAM gave it; it is needed only when `new` has a price.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why the item was refused; the outer error is a
    /// failed query.
    pub async fn create_in_tenant(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        new: NewItem,
        base_currency: Option<&str>,
    ) -> ModelResult<std::result::Result<Self, ItemError>> {
        Failure::split(Self::try_create(db, tenant_id, new, base_currency).await)
    }

    async fn try_create(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        new: NewItem,
        base_currency: Option<&str>,
    ) -> std::result::Result<Self, Failure> {
        if new.tax_rate_id.is_some() {
            return Err(ItemError::UnknownTaxRate.into());
        }
        let txn = db.begin().await?;
        let fields = Fields {
            default_warehouse_id: default_warehouse(&txn, tenant_id, new.default_warehouse_id)
                .await?,
            currency: base_currency.map(str::to_string),
            sales_price: Price::amount_in(base_currency, new.sales_price)?,
            purchase_price: Price::amount_in(base_currency, new.purchase_price)?,
            units: alt_units(base_currency, new.units)?,
            sku: new.sku,
            name: new.name,
            description: new.description,
            item_type: new.item_type,
            unit: new.unit,
            is_stocked: new.is_stocked,
            sales_account_id: new.sales_account_id,
            purchase_account_id: new.purchase_account_id,
        };
        Self::check(&txn, tenant_id, &fields, None).await?;
        let mut item = ActiveModel {
            tenant_id: ActiveValue::set(tenant_id),
            status: ActiveValue::set(ItemStatus::Active.as_str().to_string()),
            ..Default::default()
        };
        fields.assign_to(&mut item);
        let item = item.insert(&txn).await.map_err(Failure::from_write)?;
        txn.commit().await?;
        Ok(item)
    }

    /// Applies `changes`, checking the item as it will be. `base_currency` is
    /// the tenant's, as IAM gave it; it is needed only when `changes` set a
    /// price.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why the change was refused; the outer error is a
    /// failed query.
    pub async fn apply(
        self,
        db: &DatabaseConnection,
        changes: ItemChanges,
        base_currency: Option<&str>,
    ) -> ModelResult<std::result::Result<Self, ItemError>> {
        Failure::split(self.try_apply(db, changes, base_currency).await)
    }

    async fn try_apply(
        self,
        db: &DatabaseConnection,
        changes: ItemChanges,
        base_currency: Option<&str>,
    ) -> std::result::Result<Self, Failure> {
        if matches!(changes.tax_rate_id, Nullable::Value(_)) {
            return Err(ItemError::UnknownTaxRate.into());
        }
        let txn = db.begin().await?;
        let mut fields = Fields {
            units: self.alt_units(),
            sku: self.sku.clone(),
            name: self.name.clone(),
            description: self.description.clone(),
            item_type: ItemType::parse(&self.item_type).unwrap_or(ItemType::Goods),
            unit: self.unit.clone(),
            is_stocked: self.is_stocked,
            default_warehouse_id: self.default_warehouse_id,
            // IAM does not let a tenant change its base currency, so the
            // prices kept are in the same one as the prices sent.
            currency: base_currency
                .map(str::to_string)
                .or_else(|| self.currency.clone()),
            sales_price: self.sales_price,
            purchase_price: self.purchase_price,
            sales_account_id: self.sales_account_id,
            purchase_account_id: self.purchase_account_id,
        };
        if let Some(sku) = changes.sku {
            fields.sku = sku;
        }
        if let Some(name) = changes.name {
            fields.name = name;
        }
        if let Some(description) = changes.description.into_change() {
            fields.description = description;
        }
        if let Some(item_type) = changes.item_type {
            fields.item_type = item_type;
        }
        if let Some(unit) = changes.unit {
            fields.unit = unit;
        }
        if let Some(units) = changes.units {
            fields.units = alt_units(base_currency, units)?;
        }
        if let Some(is_stocked) = changes.is_stocked {
            fields.is_stocked = is_stocked;
        }
        // An archived warehouse already set stays; only a new one is checked.
        if let Some(id) = changes.default_warehouse_id.into_change() {
            fields.default_warehouse_id = default_warehouse(&txn, self.tenant_id, id).await?;
        }
        if let Some(price) = changes.sales_price.into_change() {
            fields.sales_price = Price::amount_in(base_currency, price)?;
        }
        if let Some(price) = changes.purchase_price.into_change() {
            fields.purchase_price = Price::amount_in(base_currency, price)?;
        }
        if let Some(id) = changes.sales_account_id.into_change() {
            fields.sales_account_id = id;
        }
        if let Some(id) = changes.purchase_account_id.into_change() {
            fields.purchase_account_id = id;
        }
        Self::check(&txn, self.tenant_id, &fields, Some(self.id)).await?;
        let mut item = self.into_active_model();
        fields.assign_to(&mut item);
        let item = item.update(&txn).await.map_err(Failure::from_write)?;
        txn.commit().await?;
        Ok(item)
    }

    /// Archives the item; archiving twice changes nothing.
    ///
    /// Stock is not ported yet, so this does not check that none remains
    /// (`item_has_stock` in the API contract).
    ///
    /// # Errors
    ///
    /// When the update fails.
    pub async fn archive(self, db: &DatabaseConnection) -> ModelResult<Self> {
        if self.status == ItemStatus::Archived.as_str() {
            return Ok(self);
        }
        let mut item = self.into_active_model();
        item.status = ActiveValue::set(ItemStatus::Archived.as_str().to_string());
        Ok(item.update(db).await?)
    }
}
