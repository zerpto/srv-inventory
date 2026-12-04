use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use zerpto_inventory::app::App;

use super::{
    add::add,
    call::{call, WAREHOUSES},
    owner::Owner,
};
use crate::requests::support::{RegionsStub, DISTRICT, PROVINCE};

#[tokio::test]
#[serial]
async fn update_renames_moves_and_keeps_the_code() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let _regions = RegionsStub::start();
        let warehouse = add(&request, token, json!({"code": "WH-1", "name": "Gudang 1"})).await;
        let path = format!("{WAREHOUSES}/{}", warehouse["id"].as_str().unwrap());

        let (status, resp) = call(
            &request,
            "PATCH",
            &path,
            token,
            Some(
                json!({"name": "Gudang Pusat", "code": "OTHER", "status": "archived",
                "address": {"region_id": format!("reg-{DISTRICT}"), "line1": "Jl. Baru 1"}}),
            ),
            None,
        )
        .await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["name"], "Gudang Pusat");
        assert_eq!(resp["data"]["code"], "WH-1", "the code is fixed");
        assert_eq!(
            resp["data"]["status"], "active",
            "status only changes by archiving"
        );
        assert_eq!(resp["data"]["address"]["province"], "DKI Jakarta");
        assert_eq!(resp["data"]["address"]["line1"], "Jl. Baru 1");

        // Fields left out stay as they were.
        let (_, resp) = call(
            &request,
            "PATCH",
            &path,
            token,
            Some(json!({"name": "Gudang Utama"})),
            None,
        )
        .await;
        assert_eq!(resp["data"]["name"], "Gudang Utama");
        assert_eq!(resp["data"]["address"]["line1"], "Jl. Baru 1");

        for body in [
            json!({"name": "x"}),
            json!({"address": {"region_id": format!("reg-{PROVINCE}")}}),
            json!({"address": {"line1": "x"}}),
        ] {
            let (status, resp) = call(&request, "PATCH", &path, token, Some(body), None).await;
            assert_eq!(status, 422, "{resp}");
        }
        let unknown = format!("{WAREHOUSES}/whs-00000000-0000-0000-0000-000000000000");
        let (status, _) = call(
            &request,
            "PATCH",
            &unknown,
            token,
            Some(json!({"name": "Gudang"})),
            None,
        )
        .await;
        assert_eq!(status, 404);
    })
    .await;
}
