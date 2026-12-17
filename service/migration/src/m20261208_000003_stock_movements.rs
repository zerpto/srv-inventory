use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Ported from the monolith: the ledger of every change to what a warehouse
/// holds, with `unit_cost` from its later migration. `source_id` is the
/// monolith's `source_pid`: the plain UUID of the document, which may be
/// another service's (a goods receipt or delivery of fulfillment), so it has no
/// foreign key. `tenant_id` (IAM) is a plain UUID.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "stock_movements",
            &[
                ("id", ColType::PkUuid),
                ("tenant_id", ColType::Uuid),
                ("item_id", ColType::Uuid),
                ("warehouse_id", ColType::Uuid),
                ("movement_date", ColType::Date),
                ("movement_type", ColType::String),
                ("quantity", ColType::DecimalLen(19, 2)),
                ("running_quantity", ColType::DecimalLen(19, 2)),
                ("unit_cost", ColType::DecimalLenNull(19, 4)),
                ("source_type", ColType::String),
                ("source_id", ColType::Uuid),
            ],
            &[],
        )
        .await?;
        for (col, reftable) in [("item_id", "items"), ("warehouse_id", "warehouses")] {
            m.create_foreign_key(
                ForeignKey::create()
                    .name(format!("fk-stock_movements-{col}-to-{reftable}"))
                    .from(Alias::new("stock_movements"), Alias::new(col))
                    .to(Alias::new(reftable), Alias::new("id"))
                    .on_update(ForeignKeyAction::Cascade)
                    .on_delete(ForeignKeyAction::Cascade)
                    .to_owned(),
            )
            .await?;
        }
        // The ledger of one item in a warehouse is read in order.
        m.create_index(
            Index::create()
                .name("idx_stock_movements_tenant_id_item_id_warehouse_id")
                .table(Alias::new("stock_movements"))
                .col(Alias::new("tenant_id"))
                .col(Alias::new("item_id"))
                .col(Alias::new("warehouse_id"))
                .to_owned(),
        )
        .await?;
        // The movements of one document.
        m.create_index(
            Index::create()
                .name("idx_stock_movements_tenant_id_source_type_source_id")
                .table(Alias::new("stock_movements"))
                .col(Alias::new("tenant_id"))
                .col(Alias::new("source_type"))
                .col(Alias::new("source_id"))
                .to_owned(),
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "stock_movements").await
    }
}
