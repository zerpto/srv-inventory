use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_inventory::{app::App, models::warehouses};
use zerpto_proto::inventory::v1::{StockPostingOutcome, StockSourceType};

use super::ask::{post, request};
use crate::grpc::support::warehouse;

#[tokio::test]
#[serial]
async fn an_empty_posting_into_an_archived_warehouse_is_applied() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let place = warehouse(db, tenant, "WH-1").await;
    warehouses::Model::find_in_tenant(db, tenant, place)
        .await
        .unwrap()
        .unwrap()
        .archive(db)
        .await
        .unwrap();

    let empty = request(
        tenant,
        StockSourceType::Delivery,
        Uuid::now_v7(),
        place,
        Vec::new(),
    );
    let answer = post(db, empty.clone()).await.unwrap();
    assert_eq!(answer.outcome(), StockPostingOutcome::Posted);
    assert!(answer.movements.is_empty());
    assert_eq!(post(db, empty).await.unwrap(), answer);
}
