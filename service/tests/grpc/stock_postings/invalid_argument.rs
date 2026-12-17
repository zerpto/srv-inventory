use loco_rs::testing::prelude::*;
use serial_test::serial;
use tonic::Code;
use uuid::Uuid;
use zerpto_inventory::app::App;
use zerpto_proto::inventory::v1::{PostStockMovementsRequest, StockSourceType};

use super::ask::{line, post, request};

#[tokio::test]
#[serial]
async fn a_request_breaking_a_field_rule_is_refused() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let (tenant, item, place) = (Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7());
    let receipt = |lines| {
        request(
            tenant,
            StockSourceType::GoodsReceipt,
            Uuid::now_v7(),
            place,
            lines,
        )
    };
    let delivery = |lines| {
        request(
            tenant,
            StockSourceType::Delivery,
            Uuid::now_v7(),
            place,
            lines,
        )
    };
    let changed = |change: fn(&mut PostStockMovementsRequest)| {
        let mut request = receipt(vec![line(item, "1.00", None)]);
        change(&mut request);
        request
    };

    let broken = [
        changed(|r| r.source_type = StockSourceType::Unspecified.into()),
        changed(|r| r.source_type = 99),
        changed(|r| r.tenant_id = "ten-0192f3a1-5d2c-7e44-8b1f-3c9a6e0d7b25".to_string()),
        changed(|r| r.source_id = String::new()),
        changed(|r| r.warehouse_id = "whs-0192f3a1-5d2c-7e44-8b1f-3c9a6e0d7b25".to_string()),
        changed(|r| r.date = "17-10-2026".to_string()),
        changed(|r| r.date = "2026-10-32".to_string()),
        changed(|r| r.lines[0].item_id = "itm-0192f3a1-5d2c-7e44-8b1f-3c9a6e0d7b25".to_string()),
        receipt(vec![line(item, "0.00", None)]),
        receipt(vec![line(item, "1.234", None)]),
        receipt(vec![line(item, "-1.00", None)]),
        receipt(vec![line(item, "1.00", Some("-1.0000"))]),
        receipt(vec![line(item, "1.00", Some("1.00001"))]),
        delivery(vec![line(item, "1.00", None)]),
        delivery(vec![line(item, "-1.00", Some("1.0000"))]),
        receipt((0..501).map(|_| line(item, "1.00", None)).collect()),
    ];
    for request in broken {
        let status = match post(db, request.clone()).await {
            Ok(answer) => panic!("{request:?} was answered {answer:?}"),
            Err(status) => status,
        };
        assert_eq!(status.code(), Code::InvalidArgument, "{request:?}");
    }
}
