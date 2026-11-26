use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use zerpto_inventory::app::App;

use super::{
    add::{add, simple},
    call::{call, ITEMS},
    owner::Owner,
};

#[tokio::test]
#[serial]
async fn archive_keeps_the_item() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let item = add(&request, token, simple("S-1", "Barang 1")).await;
        let path = format!("{ITEMS}/{}", item["id"].as_str().unwrap());

        let (status, body) = call(&request, "DELETE", &path, token, None, None).await;
        assert_eq!(status, 204);
        assert_eq!(body, Value::Null);
        let (status, _) = call(&request, "DELETE", &path, token, None, None).await;
        assert_eq!(status, 204, "archiving again is fine");

        let (_, got) = call(&request, "GET", &path, token, None, None).await;
        assert_eq!(got["data"]["status"], "archived");
        let (status, _) = call(
            &request,
            "POST",
            ITEMS,
            token,
            Some(json!({"sku": "S-1", "name": "Barang 2", "type": "goods"})),
            None,
        )
        .await;
        assert_eq!(status, 409, "the SKU stays taken");

        let (status, _) = call(
            &request,
            "DELETE",
            &format!("{ITEMS}/nonsense"),
            token,
            None,
            None,
        )
        .await;
        assert_eq!(status, 404);
    })
    .await;
}
