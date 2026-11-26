use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use zerpto_inventory::app::App;

use super::{
    call::{call, price, ITEMS},
    owner::Owner,
};

#[tokio::test]
#[serial]
async fn create_and_get_an_item() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let (status, warehouse) = call(
            &request,
            "POST",
            "/v1/inventory/warehouses",
            token,
            Some(json!({"code": "WH-1", "name": "Gudang 1"})),
            None,
        )
        .await;
        assert_eq!(status, 201, "{warehouse}");
        let warehouse = warehouse["data"]["id"].clone();
        // Accounts are not looked up: any well-formed account id is kept.
        let sales = "acc-0192f3a1-5d2c-7e44-8b1f-3c9a6e0d7b25";
        let purchase = "acc-0192f3a3-7b2c-7d51-8e94-2a6f0c3d9b18";

        let (status, resp) = call(
            &request,
            "POST",
            ITEMS,
            token,
            Some(json!({
                "sku": " SKU-001 ",
                "name": "Kopi Arabika",
                "description": "Biji kopi 1 kg",
                "type": "goods",
                "unit": "kg",
                "units": [
                    {"unit": "box", "factor": "12", "sales_price": price("1000000")},
                    {"unit": "sack", "factor": "25.5", "purchase_price": price("700000.5")},
                ],
                "is_stocked": true,
                "default_warehouse_id": warehouse,
                "sales_price": price("90000"),
                "purchase_price": price("65000.50"),
                "sales_account_id": sales,
                "purchase_account_id": purchase,
            })),
            None,
        )
        .await;
        assert_eq!(status, 201, "{resp}");
        assert_eq!(resp["meta"], json!({}));
        let item = &resp["data"];
        assert!(item["id"].as_str().unwrap().starts_with("itm-"));
        assert_eq!(item["sku"], "SKU-001");
        assert_eq!(item["name"], "Kopi Arabika");
        assert_eq!(item["description"], "Biji kopi 1 kg");
        assert_eq!(item["type"], "goods");
        assert_eq!(item["unit"], "kg");
        assert_eq!(item["is_stocked"], true);
        assert_eq!(item["status"], "active");
        assert_eq!(item["default_warehouse_id"], warehouse);
        assert_eq!(item["sales_account_id"], sales);
        assert_eq!(item["purchase_account_id"], purchase);
        assert_eq!(item["tax_rate_id"], Value::Null);
        assert_eq!(
            item["sales_price"],
            json!({"amount": "90000.00", "currency": "IDR"})
        );
        assert_eq!(
            item["purchase_price"],
            json!({"amount": "65000.50", "currency": "IDR"})
        );
        assert_eq!(
            item["units"],
            json!([
                {"unit": "box", "factor": "12.00", "sales_price": {"amount": "1000000.00", "currency": "IDR"}},
                {"unit": "sack", "factor": "25.50", "purchase_price": {"amount": "700000.50", "currency": "IDR"}},
            ])
        );
        assert!(item["created_at"].is_string());
        assert!(item["updated_at"].is_string());

        let id = item["id"].as_str().unwrap();
        let (status, got) =
            call(&request, "GET", &format!("{ITEMS}/{id}"), token, None, None).await;
        assert_eq!(status, 200);
        assert_eq!(got["data"]["id"], item["id"]);
        assert_eq!(got["data"]["units"], item["units"]);
        assert_eq!(got["data"]["sales_price"], item["sales_price"]);

        for bad in ["itm-00000000-0000-0000-0000-000000000000", "nonsense"] {
            let (status, _) =
                call(&request, "GET", &format!("{ITEMS}/{bad}"), token, None, None).await;
            assert_eq!(status, 404, "{bad}");
        }
    })
    .await;
}
