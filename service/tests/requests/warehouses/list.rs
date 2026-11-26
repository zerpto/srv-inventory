use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use zerpto_inventory::app::App;

use super::{
    add::add,
    call::{call, WAREHOUSES},
    owner::Owner,
};

fn codes(list: &Value) -> Vec<String> {
    list["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w["code"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
#[serial]
async fn list_is_ordered_by_code_and_filters_by_status() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let b = add(&request, token, json!({"code": "B", "name": "Gudang B"})).await;
        add(&request, token, json!({"code": "C", "name": "Gudang C"})).await;
        add(&request, token, json!({"code": "A", "name": "Gudang A"})).await;
        let path = format!("{WAREHOUSES}/{}", b["id"].as_str().unwrap());
        let (status, _) = call(&request, "DELETE", &path, token, None, None).await;
        assert_eq!(status, 204);

        let (status, list) = call(&request, "GET", WAREHOUSES, token, None, None).await;
        assert_eq!(status, 200);
        assert_eq!(codes(&list), ["A", "B", "C"]);
        assert_eq!(list["meta"]["pagination"]["total_items"], 3);
        assert_eq!(list["meta"]["pagination"]["per_page"], 25);

        for (query, expected) in [
            ("status=active", vec!["A", "C"]),
            ("status=archived", vec!["B"]),
            ("per_page=2&page=2", vec!["C"]),
        ] {
            let path = format!("{WAREHOUSES}?{query}");
            let (_, list) = call(&request, "GET", &path, token, None, None).await;
            assert_eq!(codes(&list), expected, "{query}");
        }

        for query in ["status=gone", "per_page=500", "page=0"] {
            let path = format!("{WAREHOUSES}?{query}");
            let (status, _) = call(&request, "GET", &path, token, None, None).await;
            assert_eq!(status, 400, "{query}");
        }
    })
    .await;
}
