use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_inventory::{
    app::App,
    models::warehouses::{self, NewWarehouse},
};

use super::ask_many::ask_many;

#[tokio::test]
#[serial]
async fn warehouses_are_described_and_unknown_ids_are_left_out() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let create = |code: &str, name: &str| {
        warehouses::Model::create_in_tenant(
            db,
            tenant,
            NewWarehouse {
                code: code.to_string(),
                name: name.to_string(),
                address: None,
            },
        )
    };
    let first = create("WH-1", "Gudang 1").await.unwrap().unwrap();
    let second = create("WH-2", "Gudang 2").await.unwrap().unwrap();
    let second_id = second.id.to_string();
    second.archive(db).await.unwrap();
    let (tenant, first, second) = (tenant.to_string(), first.id.to_string(), second_id);
    let stranger = Uuid::now_v7().to_string();

    // Duplicates are answered once, an archived warehouse stays, and an
    // unknown or malformed id is left out.
    let ids = [
        first.clone(),
        first.clone(),
        second.clone(),
        stranger.clone(),
        format!("whs-{first}"),
        String::new(),
    ];
    let response = ask_many(db, &tenant, &ids).await.unwrap().into_inner();
    let mut found: Vec<_> = response
        .warehouses
        .iter()
        .map(|w| (w.warehouse_id.clone(), w.code.clone(), w.name.clone()))
        .collect();
    found.sort();
    assert_eq!(
        found,
        vec![
            (first.clone(), "WH-1".to_string(), "Gudang 1".to_string()),
            (second, "WH-2".to_string(), "Gudang 2".to_string()),
        ]
    );

    // Another tenant, or a malformed one, finds nothing.
    for tenant in [stranger, format!("ten-{tenant}")] {
        let response = ask_many(db, &tenant, std::slice::from_ref(&first))
            .await
            .unwrap()
            .into_inner();
        assert!(response.warehouses.is_empty(), "{tenant}");
    }
}
