use sea_orm::DatabaseConnection;
use uuid::Uuid;
use zerpto_inventory::models::warehouses::{self, NewWarehouse};

/// Adds an active warehouse without an address to the tenant.
pub async fn warehouse(db: &DatabaseConnection, tenant: Uuid, code: &str) -> Uuid {
    warehouses::Model::create_in_tenant(
        db,
        tenant,
        NewWarehouse {
            code: code.to_string(),
            name: code.to_string(),
            address: None,
        },
    )
    .await
    .unwrap()
    .unwrap()
    .id
}
