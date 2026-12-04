use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_inventory::{
    app::App,
    models::warehouses::{self, NewWarehouse},
};
use zerpto_proto::inventory::v1::WarehouseStatus;

use super::ask::ask;

#[tokio::test]
#[serial]
async fn unknown_foreign_and_malformed_ids_are_not_found() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let warehouse = warehouses::Model::create_in_tenant(
        db,
        tenant,
        NewWarehouse {
            code: "WH-1".to_string(),
            name: "Gudang 1".to_string(),
            address: None,
        },
    )
    .await
    .unwrap()
    .unwrap();
    let (tenant, id) = (tenant.to_string(), warehouse.id.to_string());
    let stranger = Uuid::now_v7().to_string();

    for (tenant, id) in [
        (tenant.clone(), stranger.clone()),
        (stranger, id.clone()),
        (tenant.clone(), format!("whs-{id}")),
        (format!("ten-{tenant}"), id),
        (tenant, String::new()),
    ] {
        let response = ask(db, &tenant, &id).await;
        assert_eq!(
            response.status(),
            WarehouseStatus::NotFound,
            "{tenant} {id}"
        );
        assert!(response.warehouse.is_none());
    }
}
