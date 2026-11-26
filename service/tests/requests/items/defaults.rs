use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use zerpto_inventory::app::App;

use super::{add::add, owner::Owner};

#[tokio::test]
#[serial]
async fn only_sku_name_and_type_are_required() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let item = add(
            &request,
            &owner.token,
            json!({"sku": "S-1", "name": "Jasa Konsultasi", "type": "service"}),
        )
        .await;
        assert_eq!(item["unit"], "pcs");
        assert_eq!(item["units"], json!([]));
        assert_eq!(item["is_stocked"], false);
        assert_eq!(item["description"], Value::Null);
        assert_eq!(item["default_warehouse_id"], Value::Null);
        assert_eq!(item["sales_account_id"], Value::Null);
        assert_eq!(item["tax_rate_id"], Value::Null);
        assert!(item.get("sales_price").is_none(), "no price set");
    })
    .await;
}
