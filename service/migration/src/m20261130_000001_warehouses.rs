use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Ported from the monolith. `tenant_id` (IAM) and `region_id`
/// (reference-data) are other services' records, so they are plain UUIDs
/// without foreign keys.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "warehouses",
            &[
                ("id", ColType::PkUuid),
                ("tenant_id", ColType::Uuid),
                ("code", ColType::String),
                ("name", ColType::String),
                ("status", ColType::String),
                ("region_id", ColType::UuidNull),
                ("line1", ColType::StringNull),
                ("line2", ColType::StringNull),
                ("country", ColType::StringNull),
                ("province", ColType::StringNull),
                ("district", ColType::StringNull),
                ("sub_district", ColType::StringNull),
                ("village", ColType::StringNull),
                ("postal_code", ColType::StringNull),
            ],
            &[],
        )
        .await?;
        // A code is unique within a tenant.
        m.create_index(
            Index::create()
                .name("idx_warehouses_tenant_id_code")
                .table(Alias::new("warehouses"))
                .col(Alias::new("tenant_id"))
                .col(Alias::new("code"))
                .unique()
                .to_owned(),
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "warehouses").await
    }
}
