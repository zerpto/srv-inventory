use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use zerpto_inventory::app::App;

use super::{
    add::add,
    call::{call, WAREHOUSES},
    owner::Owner,
};

#[tokio::test]
#[serial]
async fn archive_keeps_the_warehouse() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let warehouse = add(&request, token, json!({"code": "WH-1", "name": "Gudang 1"})).await;
        let path = format!("{WAREHOUSES}/{}", warehouse["id"].as_str().unwrap());

        let (status, body) = call(&request, "DELETE", &path, token, None, None).await;
        assert_eq!(status, 204);
        assert_eq!(body, Value::Null);
        // Archiving again is fine.
        let (status, _) = call(&request, "DELETE", &path, token, None, None).await;
        assert_eq!(status, 204);

        // Still readable and listed, marked archived; its code stays taken.
        let (_, got) = call(&request, "GET", &path, token, None, None).await;
        assert_eq!(got["data"]["status"], "archived");
        let (_, list) = call(&request, "GET", WAREHOUSES, token, None, None).await;
        assert_eq!(list["meta"]["pagination"]["total_items"], 1);
        let (status, _) = call(
            &request,
            "POST",
            WAREHOUSES,
            token,
            Some(json!({"code": "WH-1", "name": "Gudang 2"})),
            None,
        )
        .await;
        assert_eq!(status, 409);

        let nonsense = format!("{WAREHOUSES}/nonsense");
        let (status, _) = call(&request, "DELETE", &nonsense, token, None, None).await;
        assert_eq!(status, 404);
    })
    .await;
}
