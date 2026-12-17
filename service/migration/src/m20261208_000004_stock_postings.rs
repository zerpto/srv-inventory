use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// New (the monolith posted stock inside its own documents): one row per
/// source document applied through `StockPostings/PostStockMovements`, holding
/// the request (`posting_date`, `warehouse_id`, `lines`) and the answer
/// (`movements`), so a repeated call returns the first answer and a different
/// one is told apart. `tenant_id` (IAM) and `source_id` (fulfillment's
/// document) are plain UUIDs without foreign keys.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "stock_postings",
            &[
                ("id", ColType::PkUuid),
                ("tenant_id", ColType::Uuid),
                ("source_type", ColType::String),
                ("source_id", ColType::Uuid),
                ("posting_date", ColType::Date),
                ("warehouse_id", ColType::Uuid),
                ("lines", ColType::Json),
                ("movements", ColType::Json),
            ],
            &[],
        )
        .await?;
        // A source is applied at most once.
        m.create_index(
            Index::create()
                .name("idx_stock_postings_tenant_id_source_type_source_id")
                .table(Alias::new("stock_postings"))
                .col(Alias::new("tenant_id"))
                .col(Alias::new("source_type"))
                .col(Alias::new("source_id"))
                .unique()
                .to_owned(),
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "stock_postings").await
    }
}
