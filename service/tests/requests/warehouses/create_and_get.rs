use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use zerpto_inventory::app::App;

use super::{
    call::{call, WAREHOUSES},
    owner::Owner,
};

#[tokio::test]
#[serial]
async fn create_and_get_a_warehouse() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let (status, resp) = call(
            &request,
            "POST",
            WAREHOUSES,
            &owner.token,
            Some(json!({"code": " WH-JKT-01 ", "name": "Gudang Jakarta"})),
            None,
        )
        .await;
        assert_eq!(status, 201, "{resp}");
        assert_eq!(resp["meta"], json!({}));
        let warehouse = &resp["data"];
        assert!(warehouse["id"].as_str().unwrap().starts_with("whs-"));
        assert_eq!(warehouse["code"], "WH-JKT-01");
        assert_eq!(warehouse["name"], "Gudang Jakarta");
        assert_eq!(warehouse["status"], "active");
        assert!(warehouse["created_at"].is_string());
        assert!(warehouse.get("address").is_none(), "no address yet");

        let id = warehouse["id"].as_str().unwrap();
        let (status, got) = call(
            &request,
            "GET",
            &format!("{WAREHOUSES}/{id}"),
            &owner.token,
            None,
            None,
        )
        .await;
        assert_eq!(status, 200);
        assert_eq!(got["data"]["id"], warehouse["id"]);
        assert_eq!(got["data"]["code"], warehouse["code"]);

        for bad in ["whs-00000000-0000-0000-0000-000000000000", "nonsense"] {
            let (status, _) = call(
                &request,
                "GET",
                &format!("{WAREHOUSES}/{bad}"),
                &owner.token,
                None,
                None,
            )
            .await;
            assert_eq!(status, 404, "{bad}");
        }
    })
    .await;
}
