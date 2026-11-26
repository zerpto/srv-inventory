use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use zerpto_inventory::app::App;

use super::{
    add::{add, simple},
    call::{call, ITEMS},
    owner::Owner,
};

#[tokio::test]
#[serial]
async fn update_validates_the_final_item() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        add(&request, token, simple("S-1", "Barang 1")).await;
        let item = add(
            &request,
            token,
            json!({
                "sku": "S-2", "name": "Barang 2", "type": "goods", "is_stocked": true,
                "units": [{"unit": "box", "factor": "12"}],
            }),
        )
        .await;
        let path = format!("{ITEMS}/{}", item["id"].as_str().unwrap());

        for (body, status) in [
            (json!({"sku": "S-1"}), 409),
            (json!({"sku": " "}), 422),
            (json!({"name": "x"}), 422),
            (json!({"type": "thing"}), 422),
            // It is stocked, so it cannot become a service.
            (json!({"type": "service"}), 422),
            // The base unit cannot repeat an alternative unit.
            (json!({"unit": "box"}), 422),
            (json!({"unit": " "}), 422),
            (json!({"units": [{"unit": "pcs", "factor": "2"}]}), 422),
            (json!({"sales_account_id": "nonsense"}), 422),
            (
                json!({"default_warehouse_id": "whs-00000000-0000-0000-0000-000000000000"}),
                422,
            ),
            (
                json!({"tax_rate_id": "txr-00000000-0000-0000-0000-000000000000"}),
                422,
            ),
        ] {
            let (got, resp) =
                call(&request, "PATCH", &path, token, Some(body.clone()), None).await;
            assert_eq!(got, status, "{body}: {resp}");
        }
        // Keeping its own SKU is not a clash; stock can be switched off with the type.
        let (status, resp) = call(
            &request,
            "PATCH",
            &path,
            token,
            Some(json!({"sku": "S-2", "type": "service", "is_stocked": false})),
            None,
        )
        .await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["type"], "service");

        let (status, _) = call(
            &request,
            "PATCH",
            &format!("{ITEMS}/itm-00000000-0000-0000-0000-000000000000"),
            token,
            Some(json!({"name": "Barang"})),
            None,
        )
        .await;
        assert_eq!(status, 404);
    })
    .await;
}
