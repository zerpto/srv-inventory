use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Ported from the monolith (`items.average_cost`, added there with stocked
/// income lines): the moving average cost of an item over every warehouse,
/// in the tenant's base currency, with four decimals. A goods receipt posted
/// with a unit cost folds into it; a delivery is valued at it.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.alter_table(
            Table::alter()
                .table(Alias::new("items"))
                .add_column(
                    ColumnDef::new(Alias::new("average_cost"))
                        .decimal_len(19, 4)
                        .not_null()
                        .default(0),
                )
                .to_owned(),
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m.alter_table(
            Table::alter()
                .table(Alias::new("items"))
                .drop_column(Alias::new("average_cost"))
                .to_owned(),
        )
        .await
    }
}
