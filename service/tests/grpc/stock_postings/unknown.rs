use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_inventory::app::App;
use zerpto_proto::inventory::v1::{StockPostingOutcome, StockSourceType};

use super::ask::{line, post, request};
use crate::grpc::support::{item, warehouse};

#[tokio::test]
#[serial]
async fn another_tenants_warehouse_or_items_are_unknown() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let (tenant, stranger) = (Uuid::now_v7(), Uuid::now_v7());
    let place = warehouse(db, tenant, "WH-1").await;
    let paper = item(db, tenant, "PAPER", true).await;
    let their_place = warehouse(db, stranger, "WH-1").await;
    let their_item = item(db, stranger, "PAPER", true).await;
    let made_up = Uuid::now_v7();

    let answer = post(
        db,
        request(
            tenant,
            StockSourceType::GoodsReceipt,
            Uuid::now_v7(),
            their_place,
            vec![line(paper, "1.00", None)],
        ),
    )
    .await
    .unwrap();
    assert_eq!(answer.outcome(), StockPostingOutcome::UnknownWarehouse);
    assert!(answer.unknown_item_ids.is_empty() && answer.movements.is_empty());

    let source = Uuid::now_v7();
    let answer = post(
        db,
        request(
            tenant,
            StockSourceType::GoodsReceipt,
            source,
            place,
            vec![
                line(made_up, "1.00", None),
                line(paper, "1.00", None),
                line(their_item, "1.00", None),
                line(made_up, "2.00", None),
            ],
        ),
    )
    .await
    .unwrap();
    assert_eq!(answer.outcome(), StockPostingOutcome::UnknownItem);
    assert_eq!(
        answer.unknown_item_ids,
        [made_up.to_string(), their_item.to_string()]
    );
    assert!(answer.movements.is_empty() && answer.shortages.is_empty());

    // Nothing was recorded for the refused source.
    let answer = post(
        db,
        request(
            tenant,
            StockSourceType::GoodsReceipt,
            source,
            place,
            vec![line(paper, "1.00", None)],
        ),
    )
    .await
    .unwrap();
    assert_eq!(answer.outcome(), StockPostingOutcome::Posted);
}
