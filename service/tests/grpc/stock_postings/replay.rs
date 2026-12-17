use loco_rs::testing::prelude::*;
use sea_orm::prelude::Decimal;
use serial_test::serial;
use uuid::Uuid;
use zerpto_inventory::{
    app::App,
    models::{items, stock_levels},
};
use zerpto_proto::inventory::v1::{StockPostingOutcome, StockSourceType};

use super::ask::{line, post, request};
use crate::grpc::support::{item, warehouse};

#[tokio::test]
#[serial]
async fn the_same_request_again_changes_nothing_and_returns_the_first_answer() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let place = warehouse(db, tenant, "WH-1").await;
    let paper = item(db, tenant, "PAPER", true).await;
    let receipt = request(
        tenant,
        StockSourceType::GoodsReceipt,
        Uuid::now_v7(),
        place,
        vec![line(paper, "10.00", Some("100.0000"))],
    );
    let first = post(db, receipt.clone()).await.unwrap();
    assert_eq!(first.outcome(), StockPostingOutcome::Posted);

    // Stock moves on, and the average with it.
    let later = post(
        db,
        request(
            tenant,
            StockSourceType::GoodsReceipt,
            Uuid::now_v7(),
            place,
            vec![line(paper, "10.00", Some("300.0000"))],
        ),
    )
    .await
    .unwrap();
    assert_eq!(later.outcome(), StockPostingOutcome::Posted);

    let again = post(db, receipt.clone()).await.unwrap();
    assert_eq!(again, first);
    // "10" is the same quantity as "10.00", and "100" the same cost.
    let mut written_otherwise = receipt;
    written_otherwise.lines = vec![line(paper, "10", Some("100"))];
    assert_eq!(post(db, written_otherwise).await.unwrap(), first);

    assert_eq!(
        stock_levels::Model::on_hand(db, tenant, paper, place)
            .await
            .unwrap(),
        Decimal::new(20, 0)
    );
    let paper_now = items::Model::find_in_tenant(db, tenant, paper)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(paper_now.average_cost, Decimal::new(200, 0));
}
