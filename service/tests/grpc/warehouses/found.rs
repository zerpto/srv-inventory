use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_inventory::{
    app::App,
    models::{
        address::Address,
        warehouses::{self, NewWarehouse},
    },
};
use zerpto_proto::inventory::v1::WarehouseStatus;

use super::ask::ask;

#[tokio::test]
#[serial]
async fn an_active_and_an_archived_warehouse_are_described() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let (tenant, region) = (Uuid::now_v7(), Uuid::now_v7());
    let warehouse = warehouses::Model::create_in_tenant(
        db,
        tenant,
        NewWarehouse {
            code: "WH-1".to_string(),
            name: "Gudang 1".to_string(),
            address: Some(Address {
                region_id: Some(region),
                country: Some("ID".to_string()),
                ..Address::default()
            }),
        },
    )
    .await
    .unwrap()
    .unwrap();
    let id = warehouse.id.to_string();

    let response = ask(db, &tenant.to_string(), &id).await;
    assert_eq!(response.status(), WarehouseStatus::Active);
    let found = response.warehouse.expect("the warehouse");
    assert_eq!(found.warehouse_id, id);
    assert_eq!(found.code, "WH-1");
    assert_eq!(found.name, "Gudang 1");
    assert!(found.created_at.is_some());
    let address = found.address.expect("the address");
    assert_eq!(address.region_id, Some(region.to_string()));
    assert_eq!(address.country.as_deref(), Some("ID"));
    assert_eq!(address.line1, None);

    warehouse.archive(db).await.unwrap();
    let response = ask(db, &tenant.to_string(), &id).await;
    assert_eq!(response.status(), WarehouseStatus::Archived);
    assert!(response.warehouse.is_some());
}
