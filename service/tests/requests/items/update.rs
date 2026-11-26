use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use zerpto_inventory::app::App;

use super::{
    add::add,
    call::{call, price, ITEMS},
    owner::Owner,
};

#[tokio::test]
#[serial]
async fn update_changes_only_the_fields_sent() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let account = "acc-0192f3a1-5d2c-7e44-8b1f-3c9a6e0d7b25";
        let item = add(
            &request,
            token,
            json!({
                "sku": "S-1", "name": "Kopi", "description": "Enak", "type": "goods", "unit": "kg",
                "units": [{"unit": "box", "factor": "12"}],
                "sales_price": price("100"), "purchase_price": price("60"),
                "sales_account_id": account, "purchase_account_id": account,
            }),
        )
        .await;
        let path = format!("{ITEMS}/{}", item["id"].as_str().unwrap());
        let patch = |body: Value| {
            let (request, path) = (&request, path.clone());
            async move { call(request, "PATCH", &path, token, Some(body), None).await }
        };

        let (status, resp) = patch(
            json!({"name": "Kopi Arabika", "sales_price": price("120.5"), "is_stocked": true}),
        )
        .await;
        assert_eq!(status, 200, "{resp}");
        let updated = &resp["data"];
        assert_eq!(updated["name"], "Kopi Arabika");
        assert_eq!(updated["sales_price"]["amount"], "120.50");
        assert_eq!(updated["is_stocked"], true);
        // Fields left out stay.
        assert_eq!(updated["sku"], "S-1");
        assert_eq!(updated["description"], "Enak");
        assert_eq!(updated["purchase_price"]["amount"], "60.00");
        assert_eq!(updated["sales_account_id"], account);
        assert_eq!(updated["units"], item["units"]);

        // `units` replaces the whole list; an empty list removes them all.
        let (_, resp) = patch(json!({"units": [{"unit": "sack", "factor": "25"}]})).await;
        assert_eq!(
            resp["data"]["units"],
            json!([{"unit": "sack", "factor": "25.00"}])
        );
        let (_, resp) = patch(json!({"units": []})).await;
        assert_eq!(resp["data"]["units"], json!([]));

        // `null` clears what can be cleared.
        let (_, resp) = patch(json!({
            "description": null, "default_warehouse_id": null, "sales_price": null,
            "sales_account_id": null, "purchase_account_id": null, "tax_rate_id": null,
        }))
        .await;
        let cleared = &resp["data"];
        assert_eq!(cleared["description"], Value::Null);
        assert_eq!(cleared["sales_account_id"], Value::Null);
        assert_eq!(cleared["purchase_account_id"], Value::Null);
        assert!(cleared.get("sales_price").is_none());
        assert_eq!(cleared["purchase_price"]["amount"], "60.00", "not cleared");
        let at = |value: &Value| {
            value
                .as_str()
                .unwrap()
                .parse::<chrono::DateTime<chrono::Utc>>()
                .unwrap()
        };
        assert!(
            at(&cleared["updated_at"]) > at(&item["updated_at"]),
            "updated_at moves"
        );
        assert_eq!(at(&cleared["created_at"]), at(&item["created_at"]));

        // The base unit changes too, as there is no stock or document yet.
        let (status, resp) = patch(json!({"unit": "gram"})).await;
        assert_eq!(status, 200);
        assert_eq!(resp["data"]["unit"], "gram");
    })
    .await;
}
