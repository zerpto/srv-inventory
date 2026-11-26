use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_inventory::{
    app::App,
    models::warehouses::{self, NewWarehouse, WarehouseError},
};

/// What decides between two requests that both passed the code check.
#[tokio::test]
#[serial]
async fn the_insert_refuses_a_taken_code() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let new = || NewWarehouse {
        code: "WH-1".to_string(),
        name: "Gudang 1".to_string(),
        address: None,
    };
    warehouses::Model::create_in_tenant(db, tenant, new())
        .await
        .unwrap()
        .unwrap();
    let refused = warehouses::Model::create_in_tenant(db, tenant, new())
        .await
        .unwrap()
        .unwrap_err();
    assert_eq!(refused, WarehouseError::CodeTaken);
    // Another tenant may use the same code.
    warehouses::Model::create_in_tenant(db, Uuid::now_v7(), new())
        .await
        .unwrap()
        .unwrap();
}
