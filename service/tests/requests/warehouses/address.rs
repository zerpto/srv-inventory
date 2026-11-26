use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use zerpto_inventory::app::App;

use super::{
    add::add,
    call::{call, WAREHOUSES},
    owner::Owner,
};
use crate::requests::support::{RegionsStub, DISTRICT};

#[tokio::test]
#[serial]
async fn the_address_comes_from_a_region_or_is_typed_by_hand() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let regions = RegionsStub::start();
        let district = format!("reg-{DISTRICT}");
        let jakarta = add(
            &request,
            &owner.token,
            json!({"code": "A", "name": "Gudang Jakarta", "address": {
                "region_id": district, "line1": "Jl. Kebon Sirih 10",
                "province": "typed over", "village": "Kwitang", "postal_code": "10410",
            }}),
        )
        .await;
        let address = &jakarta["address"];
        assert_eq!(address["region_id"], district);
        assert_eq!(address["country"], "ID");
        assert_eq!(address["province"], "DKI Jakarta");
        assert_eq!(address["sub_district"], "Menteng");
        assert_eq!(address["line1"], "Jl. Kebon Sirih 10");
        assert_eq!(address["line2"], Value::Null);
        // Below the tree's depth, and a postal code no region has: as typed.
        assert_eq!(address["village"], "Kwitang");
        assert_eq!(address["postal_code"], "10410");

        // A country without region data is typed by hand.
        let singapore = add(
            &request,
            &owner.token,
            json!({"code": "B", "name": "Gudang Singapura", "address": {
                "country": "sg", "postal_code": "048616",
            }}),
        )
        .await;
        assert_eq!(singapore["address"]["country"], "SG");
        assert_eq!(singapore["address"]["region_id"], Value::Null);
        assert!(singapore["address"].get("line1").is_none());

        // Reading stored addresses asks reference-data nothing.
        drop(regions);
        let (status, list) =
            call(&request, "GET", WAREHOUSES, &owner.token, None, None).await;
        assert_eq!(status, 200, "{list}");
        assert_eq!(list["data"][0]["address"]["region_id"], district);
        assert_eq!(list["data"][1]["address"]["country"], "SG");
    })
    .await;
}
