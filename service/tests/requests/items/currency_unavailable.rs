use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_inventory::app::App;

use super::{
    add::{add, simple},
    call::{call, price, ITEMS},
};
use crate::requests::support::{token_for, AuthorizationStub};

#[tokio::test]
#[serial]
async fn a_price_that_cannot_be_checked_is_refused() {
    request::<App, _, _>(|request, ctx| async move {
        let user = Uuid::now_v7();
        // IAM answers permissions, but not the tenant's currency.
        let _iam = AuthorizationStub::start(&[(user, &["zerpto.inventory.items.manage"])]);
        let token = token_for(&ctx, user, Uuid::now_v7());

        let mut priced = simple("S-1", "Barang 1");
        priced["sales_price"] = price("5");
        let (status, resp) = call(&request, "POST", ITEMS, &token, Some(priced), None).await;
        assert_eq!(status, 503, "{resp}");

        // Without a price nothing has to be asked, clearing one included.
        let item = add(&request, &token, simple("S-1", "Barang 1")).await;
        let path = format!("{ITEMS}/{}", item["id"].as_str().unwrap());
        let (status, resp) = call(
            &request,
            "PATCH",
            &path,
            &token,
            Some(json!({"name": "Barang Baru", "sales_price": null,
                "units": [{"unit": "box", "factor": "2"}]})),
            None,
        )
        .await;
        assert_eq!(status, 200, "{resp}");

        let (status, _) = call(
            &request,
            "PATCH",
            &path,
            &token,
            Some(json!({"name": "Barang Lain", "sales_price": price("5")})),
            None,
        )
        .await;
        assert_eq!(status, 503);
        let (_, got) = call(&request, "GET", &path, &token, None, None).await;
        assert_eq!(got["data"]["name"], "Barang Baru", "nothing changed");
    })
    .await;
}
