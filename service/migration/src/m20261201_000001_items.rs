use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Ported from the monolith.
///
/// `tenant_id` (IAM) and the account ids (accounting) are other services'
/// records, so they are plain UUIDs without foreign keys. `currency` is new:
/// the tenant's base currency as IAM gave it when a price was last saved, so
/// reading a price asks nothing of IAM.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "items",
            &[
                ("id", ColType::PkUuid),
                ("tenant_id", ColType::Uuid),
                ("sku", ColType::String),
                ("name", ColType::String),
                ("description", ColType::TextNull),
                ("item_type", ColType::String),
                ("unit", ColType::String),
                // Alternative units, as a JSON list; they are read and written with the item.
                ("units", ColType::Json),
                ("is_stocked", ColType::Boolean),
                ("currency", ColType::StringNull),
                ("sales_price", ColType::DecimalLenNull(19, 2)),
                ("purchase_price", ColType::DecimalLenNull(19, 2)),
                ("status", ColType::String),
                ("default_warehouse_id", ColType::UuidNull),
                ("sales_account_id", ColType::UuidNull),
                ("purchase_account_id", ColType::UuidNull),
            ],
            &[],
        )
        .await?;
        // An SKU is unique within a tenant.
        m.create_index(
            Index::create()
                .name("idx_items_tenant_id_sku")
                .table(Alias::new("items"))
                .col(Alias::new("tenant_id"))
                .col(Alias::new("sku"))
                .unique()
                .to_owned(),
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "items").await
    }
}
