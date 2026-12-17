//! `SeaORM` entity for the `stock_levels` table.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "stock_levels")]
pub struct Model {
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    #[sea_orm(unique_key = "idx_stock_levels_tenant_id_item_id_warehouse_id")]
    pub tenant_id: Uuid,
    #[sea_orm(unique_key = "idx_stock_levels_tenant_id_item_id_warehouse_id")]
    pub item_id: Uuid,
    #[sea_orm(unique_key = "idx_stock_levels_tenant_id_item_id_warehouse_id")]
    pub warehouse_id: Uuid,
    #[sea_orm(column_type = "Decimal(Some((19, 2)))")]
    pub quantity: Decimal,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}
