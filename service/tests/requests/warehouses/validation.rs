use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use zerpto_inventory::app::App;

use super::{
    add::add,
    call::{call, WAREHOUSES},
    owner::Owner,
};
use crate::requests::support::{RegionsStub, PROVINCE};

#[tokio::test]
#[serial]
async fn create_validates_input_and_the_address() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let _regions = RegionsStub::start();
        add(
            &request,
            &owner.token,
            json!({"code": "WH-1", "name": "Gudang 1"}),
        )
        .await;

        // Field rules list the field in `details`.
        for (body, field) in [
            (json!({"code": " ", "name": "Gudang"}), "code"),
            (json!({"code": "X", "name": "x"}), "name"),
            (
                json!({"code": "X", "name": "Gudang", "address": {"region_id": "nonsense"}}),
                "address.region_id",
            ),
        ] {
            let (status, resp) = call(
                &request,
                "POST",
                WAREHOUSES,
                &owner.token,
                Some(body),
                None,
            )
            .await;
            assert_eq!(status, 422, "{field}: {resp}");
            assert_eq!(resp["error"]["details"][0]["field"], field, "{resp}");
        }

        // The other refusals are told apart by status and message only.
        let cases = [
            (
                json!({"code": "WH-1", "name": "Gudang 2"}),
                409,
                "already uses this code",
            ),
            (
                json!({"code": "X", "name": "Gudang", "address": {"region_id": "reg-00000000-0000-0000-0000-000000000000"}}),
                422,
                "does not exist",
            ),
            (
                json!({"code": "X", "name": "Gudang", "address": {"country": "ID", "line1": "Jl. A"}}),
                422,
                "cannot be typed by hand",
            ),
            (
                json!({"code": "X", "name": "Gudang", "address": {"region_id": format!("reg-{PROVINCE}")}}),
                422,
                "deeper in the hierarchy",
            ),
            (
                json!({"code": "X", "name": "Gudang", "address": {"line1": "Jl. A"}}),
                422,
                "valid country code",
            ),
        ];
        for (body, status, message) in cases {
            let (got, resp) = call(
                &request,
                "POST",
                WAREHOUSES,
                &owner.token,
                Some(body),
                None,
            )
            .await;
            assert_eq!(got, status, "{message}: {resp}");
            assert!(
                resp["error"]["message"].as_str().unwrap().contains(message),
                "{message}: {resp}"
            );
        }
        let (_, list) = call(&request, "GET", WAREHOUSES, &owner.token, None, None).await;
        assert_eq!(
            list["meta"]["pagination"]["total_items"], 1,
            "nothing was kept"
        );
    })
    .await;
}
