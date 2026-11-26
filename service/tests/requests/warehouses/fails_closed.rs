use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use zerpto_inventory::app::App;

use super::{
    add::add,
    call::{call, WAREHOUSES},
    owner::Owner,
};
use crate::requests::support::DISTRICT;

#[tokio::test]
#[serial]
async fn an_address_that_cannot_be_checked_is_refused() {
    request::<App, _, _>(|request, ctx| async move {
        // No reference-data stand-in is running.
        let owner = Owner::sign_in(&ctx);
        let (status, resp) = call(
            &request,
            "POST",
            WAREHOUSES,
            &owner.token,
            Some(json!({"code": "A", "name": "Gudang", "address": {
                "region_id": format!("reg-{DISTRICT}"),
            }})),
            None,
        )
        .await;
        assert_eq!(status, 503, "{resp}");

        // Without an address nothing has to be asked.
        let warehouse = add(
            &request,
            &owner.token,
            json!({"code": "A", "name": "Gudang"}),
        )
        .await;
        let path = format!("{WAREHOUSES}/{}", warehouse["id"].as_str().unwrap());
        let (status, _) = call(
            &request,
            "PATCH",
            &path,
            &owner.token,
            Some(json!({"name": "Gudang Baru", "address": {"country": "SG"}})),
            None,
        )
        .await;
        assert_eq!(status, 503);
        let (_, got) = call(&request, "GET", &path, &owner.token, None, None).await;
        assert_eq!(got["data"]["name"], "Gudang", "nothing changed");
    })
    .await;
}
