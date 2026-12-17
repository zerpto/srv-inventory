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
async fn a_delivery_takes_stock_at_the_average_cost() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let place = warehouse(db, tenant, "WH-1").await;
    let paper = item(db, tenant, "PAPER", true).await;
    let free = item(db, tenant, "FREE", true).await;
    let received = post(
        db,
        request(
            tenant,
            StockSourceType::GoodsReceipt,
            Uuid::now_v7(),
            place,
            vec![
                line(paper, "10.00", Some("150.0000")),
                line(free, "2.00", None),
            ],
        ),
    )
    .await
    .unwrap();
    assert_eq!(received.outcome(), StockPostingOutcome::Posted);

    let answer = post(
        db,
        request(
            tenant,
            StockSourceType::Delivery,
            Uuid::now_v7(),
            place,
            vec![
                line(paper, "-4.00", None),
                line(free, "-1.00", None),
                line(paper, "-2.00", None),
            ],
        ),
    )
    .await
    .unwrap();

    assert_eq!(answer.outcome(), StockPostingOutcome::Posted);
    let moved: Vec<_> = answer
        .movements
        .iter()
        .map(|m| {
            (
                m.quantity.as_str(),
                m.unit_cost.as_deref(),
                m.value.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        moved,
        [
            ("-4.00", Some("150.0000"), Some("-600.00")),
            // An item with no cost yet has none.
            ("-1.00", None, None),
            ("-2.00", Some("150.0000"), Some("-300.00")),
        ]
    );
    assert_eq!(
        stock_levels::Model::on_hand(db, tenant, paper, place)
            .await
            .unwrap(),
        Decimal::new(4, 0)
    );
}
