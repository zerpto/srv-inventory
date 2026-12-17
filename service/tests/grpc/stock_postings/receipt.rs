use loco_rs::testing::prelude::*;
use sea_orm::{prelude::Decimal, ColumnTrait, EntityTrait, QueryFilter, QueryOrder};
use serial_test::serial;
use uuid::Uuid;
use zerpto_inventory::{
    app::App,
    models::{items, stock_levels, stock_movements},
};
use zerpto_proto::inventory::v1::{StockPostingOutcome, StockSourceType};

use super::ask::{line, post, request};
use crate::grpc::support::{item, warehouse};

#[tokio::test]
#[serial]
async fn a_receipt_adds_stock_and_folds_its_cost_into_the_average() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let place = warehouse(db, tenant, "WH-1").await;
    let paper = item(db, tenant, "PAPER", true).await;
    let ink = item(db, tenant, "INK", true).await;
    let service = item(db, tenant, "SETUP", false).await;
    let receipt = Uuid::now_v7();

    let answer = post(
        db,
        request(
            tenant,
            StockSourceType::GoodsReceipt,
            receipt,
            place,
            vec![
                line(paper, "10.00", Some("100.0000")),
                line(service, "1.00", Some("5.0000")),
                line(paper, "10.00", Some("200.0000")),
                line(ink, "3.00", None),
            ],
        ),
    )
    .await
    .expect("a normal answer");

    assert_eq!(answer.outcome(), StockPostingOutcome::Posted);
    assert!(answer.shortages.is_empty() && answer.unknown_item_ids.is_empty());
    // One per line of a stocked item, in request order: the service is left out.
    let moved: Vec<_> = answer
        .movements
        .iter()
        .map(|m| {
            (
                m.item_id.clone(),
                m.quantity.as_str(),
                m.unit_cost.as_deref(),
                m.value.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        moved,
        [
            (
                paper.to_string(),
                "10.00",
                Some("100.0000"),
                Some("1000.00")
            ),
            (
                paper.to_string(),
                "10.00",
                Some("200.0000"),
                Some("2000.00")
            ),
            (ink.to_string(), "3.00", None, None),
        ]
    );

    // 10 at 100 then 10 at 200 average to 150.
    let paper_now = items::Model::find_in_tenant(db, tenant, paper)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(paper_now.average_cost, Decimal::new(150, 0));
    let ink_now = items::Model::find_in_tenant(db, tenant, ink)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(ink_now.average_cost, Decimal::ZERO);

    assert_eq!(
        stock_levels::Model::on_hand(db, tenant, paper, place)
            .await
            .unwrap(),
        Decimal::new(20, 0)
    );
    assert_eq!(
        stock_levels::Model::on_hand(db, tenant, service, place)
            .await
            .unwrap(),
        Decimal::ZERO
    );

    let ledger = stock_movements::Entity::find()
        .filter(stock_movements::Column::TenantId.eq(tenant))
        .order_by_asc(stock_movements::Column::Id)
        .all(db)
        .await
        .unwrap();
    assert_eq!(ledger.len(), 3);
    assert!(ledger.iter().all(|m| m.movement_type == "receipt"
        && m.source_type == "goods_receipt"
        && m.source_id == receipt
        && m.warehouse_id == place
        && m.movement_date.to_string() == "2026-10-17"));
    assert_eq!(ledger[0].running_quantity, Decimal::new(10, 0));
    assert_eq!(ledger[1].running_quantity, Decimal::new(20, 0));
    assert_eq!(ledger[1].unit_cost, Some(Decimal::new(200, 0)));
    assert_eq!(ledger[2].unit_cost, None);
}
