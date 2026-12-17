//! `SeaORM` entity for the `stock_postings` table.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "stock_postings")]
pub struct Model {
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    #[sea_orm(unique_key = "idx_stock_postings_tenant_id_source_type_source_id")]
    pub tenant_id: Uuid,
    #[sea_orm(unique_key = "idx_stock_postings_tenant_id_source_type_source_id")]
    pub source_type: String,
    #[sea_orm(unique_key = "idx_stock_postings_tenant_id_source_type_source_id")]
    pub source_id: Uuid,
    pub posting_date: Date,
    pub warehouse_id: Uuid,
    pub lines: Json,
    pub movements: Json,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}
