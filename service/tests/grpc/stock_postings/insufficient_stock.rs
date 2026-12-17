use loco_rs::testing::prelude::*;
use sea_orm::{prelude::Decimal, ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter};
use serial_test::serial;
use uuid::Uuid;
use zerpto_inventory::{
    app::App,
    models::{stock_levels, stock_movements},
};
use zerpto_proto::inventory::v1::{StockPostingOutcome, StockSourceType};

use super::ask::{line, post, request};
use crate::grpc::support::{item, warehouse};

#[tokio::test]
#[serial]
async fn a_delivery_of_more_than_is_held_moves_nothing_and_can_be_posted_later() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let place = warehouse(db, tenant, "WH-1").await;
    let other = warehouse(db, tenant, "WH-2").await;
    let paper = item(db, tenant, "PAPER", true).await;
    let ink = item(db, tenant, "INK", true).await;
    for (into, quantity) in [(place, "5.00"), (other, "50.00")] {
        let answer = post(
            db,
            request(
                tenant,
                StockSourceType::GoodsReceipt,
                Uuid::now_v7(),
                into,
                vec![line(paper, quantity, None), line(ink, "1.00", None)],
            ),
        )
        .await
        .unwrap();
        assert_eq!(answer.outcome(), StockPostingOutcome::Posted);
    }
    let movements_before = stock_movements::Entity::find()
        .filter(stock_movements::Column::TenantId.eq(tenant))
        .count(db)
        .await
        .unwrap();

    // Each line fits on its own; together they take 6 of the 5 held here
    // (the other warehouse does not count). Ink is short too.
    let delivery = Uuid::now_v7();
    let answer = post(
        db,
        request(
            tenant,
            StockSourceType::Delivery,
            delivery,
            place,
            vec![
                line(paper, "-3.00", None),
                line(ink, "-1.50", None),
                line(paper, "-3.00", None),
            ],
        ),
    )
    .await
    .unwrap();

    assert_eq!(answer.outcome(), StockPostingOutcome::InsufficientStock);
    assert!(answer.movements.is_empty() && answer.unknown_item_ids.is_empty());
    let short: Vec<_> = answer
        .shortages
        .iter()
        .map(|s| {
            (
                s.item_id.clone(),
                s.requested_quantity.as_str(),
                s.on_hand_quantity.as_str(),
            )
        })
        .collect();
    assert_eq!(
        short,
        [
            (paper.to_string(), "6.00", "5.00"),
            (ink.to_string(), "1.50", "1.00"),
        ]
    );
    assert_eq!(
        stock_levels::Model::on_hand(db, tenant, paper, place)
            .await
            .unwrap(),
        Decimal::new(5, 0)
    );
    let movements_after = stock_movements::Entity::find()
        .filter(stock_movements::Column::TenantId.eq(tenant))
        .count(db)
        .await
        .unwrap();
    assert_eq!(movements_after, movements_before);

    // Nothing was recorded, so the same source posts once it fits.
    let answer = post(
        db,
        request(
            tenant,
            StockSourceType::Delivery,
            delivery,
            place,
            vec![line(paper, "-5.00", None)],
        ),
    )
    .await
    .unwrap();
    assert_eq!(answer.outcome(), StockPostingOutcome::Posted);
    assert_eq!(
        stock_levels::Model::on_hand(db, tenant, paper, place)
            .await
            .unwrap(),
        Decimal::ZERO
    );
}
