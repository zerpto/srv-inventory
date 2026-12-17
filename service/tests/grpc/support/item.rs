use sea_orm::DatabaseConnection;
use uuid::Uuid;
use zerpto_inventory::models::items::{self, ItemType, NewItem};

/// Adds an active item to the tenant's catalogue; goods when `stocked`, a
/// service otherwise.
pub async fn item(db: &DatabaseConnection, tenant: Uuid, sku: &str, stocked: bool) -> Uuid {
    items::Model::create_in_tenant(
        db,
        tenant,
        NewItem {
            sku: sku.to_string(),
            name: sku.to_string(),
            description: None,
            item_type: if stocked {
                ItemType::Goods
            } else {
                ItemType::Service
            },
            unit: "pcs".to_string(),
            units: Vec::new(),
            is_stocked: stocked,
            default_warehouse_id: None,
            sales_price: None,
            purchase_price: None,
            sales_account_id: None,
            purchase_account_id: None,
            tax_rate_id: None,
        },
        None,
    )
    .await
    .unwrap()
    .unwrap()
    .id
}
