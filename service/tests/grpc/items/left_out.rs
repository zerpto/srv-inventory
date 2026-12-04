use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_inventory::{
    app::App,
    models::items::{self, ItemType, NewItem},
};

use super::ask::ask;

#[tokio::test]
#[serial]
async fn unknown_foreign_and_malformed_ids_are_left_out() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let item = items::Model::create_in_tenant(
        db,
        tenant,
        NewItem {
            sku: "S-1".to_string(),
            name: "Kopi".to_string(),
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
        },
        None,
    )
    .await
    .unwrap()
    .unwrap();
    let (tenant, id) = (tenant.to_string(), item.id.to_string());
    let stranger = Uuid::now_v7().to_string();

    let ids = [
        id.clone(),
        stranger.clone(),
        format!("itm-{id}"),
        String::new(),
    ];
    let response = ask(db, &tenant, &ids).await.unwrap().into_inner();
    assert_eq!(response.items.len(), 1);
    assert_eq!(response.items[0].item_id, id);

    for tenant in [stranger, format!("ten-{tenant}")] {
        let response = ask(db, &tenant, std::slice::from_ref(&id))
            .await
            .unwrap()
            .into_inner();
        assert!(response.items.is_empty(), "{tenant}");
    }
}
