use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_inventory::{
    app::App,
    models::items::{self, ItemError, ItemType, NewItem},
};

#[tokio::test]
#[serial]
async fn a_sku_is_unique_within_a_tenant() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let new = || NewItem {
        sku: "S-1".to_string(),
        name: "Barang 1".to_string(),
        description: None,
        item_type: ItemType::Goods,
        unit: "pcs".to_string(),
        units: Vec::new(),
        is_stocked: false,
        default_warehouse_id: None,
        sales_price: None,
        purchase_price: None,
        sales_account_id: None,
        purchase_account_id: None,
        tax_rate_id: None,
    };
    items::Model::create_in_tenant(db, tenant, new(), None)
        .await
        .unwrap()
        .unwrap();
    let refused = items::Model::create_in_tenant(db, tenant, new(), None)
        .await
        .unwrap()
        .unwrap_err();
    assert_eq!(refused, ItemError::SkuTaken);
    // Another tenant may use the same SKU.
    items::Model::create_in_tenant(db, Uuid::now_v7(), new(), None)
        .await
        .unwrap()
        .unwrap();
}
