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
async fn prices_must_be_in_the_base_currency() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let dollars = json!({"amount": "5", "currency": "USD"});
        for extra in [
            json!({"sales_price": dollars}),
            json!({"purchase_price": dollars}),
            json!({"units": [{"unit": "box", "factor": "2", "sales_price": dollars}]}),
        ] {
            let mut body = simple("S-1", "Barang 1");
            body.as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            let (status, resp) = call(&request, "POST", ITEMS, token, Some(body), None).await;
            assert_eq!(status, 422, "{resp}");
            assert!(resp["error"]["message"]
                .as_str()
                .unwrap()
                .contains("base currency"));
        }

        // The code is read ignoring case.
        let item = add(
            &request,
            token,
            json!({"sku": "S-1", "name": "Barang 1", "type": "goods",
                "sales_price": {"amount": "5", "currency": "idr"}}),
        )
        .await;
        assert_eq!(item["sales_price"]["currency"], "IDR");
        let path = format!("{ITEMS}/{}", item["id"].as_str().unwrap());
        let (status, _) = call(
            &request,
            "PATCH",
            &path,
            token,
            Some(json!({"purchase_price": dollars})),
            None,
        )
        .await;
        assert_eq!(status, 422);
        let (_, got) = call(&request, "GET", &path, token, None, None).await;
        assert!(
            got["data"].get("purchase_price").is_none(),
            "nothing changed"
        );
    })
    .await;
}
