use loco_rs::testing::prelude::*;
use sea_orm::prelude::Decimal;
use serial_test::serial;
use uuid::Uuid;
use zerpto_inventory::{app::App, models::stock_levels};
use zerpto_proto::inventory::v1::{StockPostingOutcome, StockSourceType};

use super::ask::{line, post, request};
use crate::grpc::support::{item, warehouse};

#[tokio::test]
#[serial]
async fn a_different_request_for_an_applied_source_is_a_conflict() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let place = warehouse(db, tenant, "WH-1").await;
    let other = warehouse(db, tenant, "WH-2").await;
    let paper = item(db, tenant, "PAPER", true).await;
    let source = Uuid::now_v7();
    let applied = request(
        tenant,
        StockSourceType::GoodsReceipt,
        source,
        place,
        vec![line(paper, "10.00", Some("100.0000"))],
    );
    assert_eq!(
        post(db, applied.clone()).await.unwrap().outcome(),
        StockPostingOutcome::Posted
    );

    let mut other_quantity = applied.clone();
    other_quantity.lines = vec![line(paper, "11.00", Some("100.0000"))];
    let mut other_cost = applied.clone();
    other_cost.lines = vec![line(paper, "10.00", None)];
    let mut other_date = applied.clone();
    other_date.date = "2026-10-18".to_string();
    let mut other_place = applied.clone();
    other_place.warehouse_id = other.to_string();
    let mut no_lines = applied.clone();
    no_lines.lines = Vec::new();
    for different in [
        other_quantity,
        other_cost,
        other_date,
        other_place,
        no_lines,
    ] {
        let answer = post(db, different).await.unwrap();
        assert_eq!(answer.outcome(), StockPostingOutcome::SourceConflict);
        assert!(answer.movements.is_empty());
    }
    assert_eq!(
        stock_levels::Model::on_hand(db, tenant, paper, place)
            .await
            .unwrap(),
        Decimal::new(10, 0)
    );

    // The same document id as a delivery is another source.
    let delivery = request(
        tenant,
        StockSourceType::Delivery,
        source,
        place,
        vec![line(paper, "-1.00", None)],
    );
    assert_eq!(
        post(db, delivery).await.unwrap().outcome(),
        StockPostingOutcome::Posted
    );
}
