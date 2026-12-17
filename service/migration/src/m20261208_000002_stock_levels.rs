use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Ported from the monolith: what a warehouse holds of an item. `tenant_id`
/// (IAM) is a plain UUID without a foreign key; items and warehouses are this
/// service's own tables.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "stock_levels",
            &[
                ("id", ColType::PkUuid),
                ("tenant_id", ColType::Uuid),
                ("item_id", ColType::Uuid),
                ("warehouse_id", ColType::Uuid),
                ("quantity", ColType::DecimalLen(19, 2)),
            ],
            &[],
        )
        .await?;
        for (col, reftable) in [("item_id", "items"), ("warehouse_id", "warehouses")] {
            m.create_foreign_key(
                ForeignKey::create()
                    .name(format!("fk-stock_levels-{col}-to-{reftable}"))
                    .from(Alias::new("stock_levels"), Alias::new(col))
                    .to(Alias::new(reftable), Alias::new("id"))
                    .on_update(ForeignKeyAction::Cascade)
                    .on_delete(ForeignKeyAction::Cascade)
                    .to_owned(),
            )
            .await?;
        }
        // One balance per item in a warehouse.
        m.create_index(
            Index::create()
                .name("idx_stock_levels_tenant_id_item_id_warehouse_id")
                .table(Alias::new("stock_levels"))
                .col(Alias::new("tenant_id"))
                .col(Alias::new("item_id"))
                .col(Alias::new("warehouse_id"))
                .unique()
                .to_owned(),
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "stock_levels").await
    }
}
