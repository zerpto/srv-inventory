//! `SeaORM` entity for the `items` table.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "items")]
pub struct Model {
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    #[sea_orm(unique_key = "idx_items_tenant_id_sku")]
    pub tenant_id: Uuid,
    #[sea_orm(unique_key = "idx_items_tenant_id_sku")]
    pub sku: String,
    pub name: String,
    #[sea_orm(column_type = "Text", nullable)]
    pub description: Option<String>,
    pub item_type: String,
    pub unit: String,
    pub units: Json,
    pub is_stocked: bool,
    pub currency: Option<String>,
    #[sea_orm(column_type = "Decimal(Some((19, 2)))", nullable)]
    pub sales_price: Option<Decimal>,
    #[sea_orm(column_type = "Decimal(Some((19, 2)))", nullable)]
    pub purchase_price: Option<Decimal>,
    pub status: String,
    pub default_warehouse_id: Option<Uuid>,
    pub sales_account_id: Option<Uuid>,
    pub purchase_account_id: Option<Uuid>,
    /// Moving average cost over every warehouse, four decimals; zero until a
    /// receipt brings a cost.
    #[sea_orm(column_type = "Decimal(Some((19, 4)))")]
    pub average_cost: Decimal,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}
