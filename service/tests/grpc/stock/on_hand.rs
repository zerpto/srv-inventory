use std::collections::HashMap;

use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_inventory::app::App;
use zerpto_proto::inventory::v1::{StockPostingOutcome, StockSourceType};

use super::ask::ask;
use crate::grpc::{
    stock_postings::ask::{line, post, request},
    support::{item, warehouse},
};

#[tokio::test]
#[serial]
async fn stock_is_summed_over_warehouses_and_only_the_tenants() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let (tenant, stranger) = (Uuid::now_v7(), Uuid::now_v7());
    let (north, south) = (
        warehouse(db, tenant, "WH-N").await,
        warehouse(db, tenant, "WH-S").await,
    );
    let paper = item(db, tenant, "PAPER", true).await;
    let ink = item(db, tenant, "INK", true).await;
    let empty = item(db, tenant, "EMPTY", true).await;
    let their_place = warehouse(db, stranger, "WH-N").await;
    let their_item = item(db, stranger, "PAPER", true).await;
    for (tenant, place, lines) in [
        (
            tenant,
            north,
            vec![line(paper, "10.00", None), line(ink, "1.25", None)],
        ),
        (tenant, south, vec![line(paper, "2.50", None)]),
        (stranger, their_place, vec![line(their_item, "7.00", None)]),
    ] {
        let answer = post(
            db,
            request(
                tenant,
                StockSourceType::GoodsReceipt,
                Uuid::now_v7(),
                place,
                lines,
            ),
        )
        .await
        .unwrap();
        assert_eq!(answer.outcome(), StockPostingOutcome::Posted);
    }
    let answer = post(
        db,
        request(
            tenant,
            StockSourceType::Delivery,
            Uuid::now_v7(),
            north,
            vec![line(paper, "-0.50", None)],
        ),
    )
    .await
    .unwrap();
    assert_eq!(answer.outcome(), StockPostingOutcome::Posted);

    let asked = [paper, ink, empty, their_item, Uuid::now_v7()].map(|id| id.to_string());
    let mut asked = asked.to_vec();
    asked.push("itm-0192f3a1-5d2c-7e44-8b1f-3c9a6e0d7b25".to_string());
    let response = ask(db, &tenant.to_string(), &asked).await.unwrap();
    let found: HashMap<String, String> = response
        .stock
        .into_iter()
        .map(|stock| (stock.item_id, stock.quantity))
        .collect();
    assert_eq!(
        found,
        HashMap::from([
            (paper.to_string(), "12.00".to_string()),
            (ink.to_string(), "1.25".to_string()),
        ])
    );

    let unknown_tenant = ask(db, "not-a-uuid", &[paper.to_string()]).await.unwrap();
    assert!(unknown_tenant.stock.is_empty());
}
