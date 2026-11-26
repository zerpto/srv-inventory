use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use zerpto_inventory::app::App;

use super::{
    add::{add, simple},
    call::{call, price, ITEMS},
    owner::Owner,
};

fn with(extra: &Value) -> Value {
    let mut body = simple("S-2", "Barang 2");
    for (key, value) in extra.as_object().unwrap() {
        body[key] = value.clone();
    }
    body
}

#[tokio::test]
#[serial]
async fn create_validates_input() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        add(&request, token, simple("S-1", "Barang 1")).await;

        // Field rules list the field in `details`.
        let fields = [
            (simple(" ", "Barang"), "sku"),
            (simple("S-2", "x"), "name"),
            (json!({"sku": "S-2", "name": "Barang", "type": "thing"}), "type"),
            (with(&json!({"sales_account_id": "nonsense"})), "sales_account_id"),
            (with(&json!({"default_warehouse_id": "nonsense"})), "default_warehouse_id"),
            (with(&json!({"units": [{"unit": "box", "factor": "0"}]})), "units[0].factor"),
            (with(&json!({"units": [{"unit": "box", "factor": "-1"}]})), "units[0].factor"),
            (with(&json!({"units": [{"unit": "box", "factor": "1.005"}]})), "units[0].factor"),
            (with(&json!({"units": [{"unit": "box", "factor": "twelve"}]})), "units[0].factor"),
            (with(&json!({"units": [{"unit": " ", "factor": "2"}]})), "units[0].unit"),
            (with(&json!({"sales_price": price("-5")})), "sales_price"),
            (with(&json!({"sales_price": price("1.005")})), "sales_price"),
            (
                with(&json!({"purchase_price": {"amount": "5", "currency": "rupiah"}})),
                "purchase_price",
            ),
        ];
        for (body, field) in fields {
            let (status, resp) = call(&request, "POST", ITEMS, token, Some(body), None).await;
            assert_eq!(status, 422, "{field}: {resp}");
            assert_eq!(resp["error"]["details"][0]["field"], field, "{resp}");
        }

        // The other refusals are told apart by status and message only.
        let cases = [
            (simple("S-1", "Barang lain"), 409, "already uses this SKU"),
            (
                with(&json!({"default_warehouse_id": "whs-00000000-0000-0000-0000-000000000000"})),
                422,
                "warehouse does not exist",
            ),
            (
                with(&json!({"tax_rate_id": "txr-00000000-0000-0000-0000-000000000000"})),
                422,
                "tax rate does not exist",
            ),
            (
                json!({"sku": "S-2", "name": "Jasa", "type": "service", "is_stocked": true}),
                422,
                "Only goods",
            ),
            (
                with(&json!({"unit": "box", "units": [{"unit": "BOX", "factor": "2"}]})),
                422,
                "repeats",
            ),
            (
                with(&json!({"units": [{"unit": "box", "factor": "2"}, {"unit": "Box", "factor": "3"}]})),
                422,
                "repeats",
            ),
        ];
        for (body, status, message) in cases {
            let (got, resp) = call(&request, "POST", ITEMS, token, Some(body), None).await;
            assert_eq!(got, status, "{message}: {resp}");
            assert!(
                resp["error"]["message"].as_str().unwrap().contains(message),
                "{message}: {resp}"
            );
        }
        let (_, list) = call(&request, "GET", ITEMS, token, None, None).await;
        assert_eq!(
            list["meta"]["pagination"]["total_items"], 1,
            "nothing was kept"
        );
    })
    .await;
}
