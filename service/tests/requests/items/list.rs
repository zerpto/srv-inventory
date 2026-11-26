use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use zerpto_inventory::app::App;

use super::{
    add::add,
    call::{call, ITEMS},
    owner::Owner,
};

fn skus(list: &Value) -> Vec<String> {
    list["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["sku"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
#[serial]
async fn list_filters_searches_sorts_and_pages() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let b = add(
            &request,
            token,
            json!({"sku": "B-2", "name": "Kopi Robusta", "type": "goods", "is_stocked": true}),
        )
        .await;
        add(
            &request,
            token,
            json!({"sku": "C-3", "name": "Jasa Kirim", "type": "service"}),
        )
        .await;
        add(
            &request,
            token,
            json!({"sku": "A-1", "name": "Teh Hijau", "type": "goods"}),
        )
        .await;
        let path = format!("{ITEMS}/{}", b["id"].as_str().unwrap());
        let (status, _) = call(&request, "DELETE", &path, token, None, None).await;
        assert_eq!(status, 204);

        let (status, list) = call(&request, "GET", ITEMS, token, None, None).await;
        assert_eq!(status, 200);
        assert_eq!(skus(&list), ["A-1", "B-2", "C-3"]);
        assert_eq!(list["meta"]["pagination"]["total_items"], 3);

        for (query, expected) in [
            ("status=archived", vec!["B-2"]),
            ("status=active", vec!["A-1", "C-3"]),
            ("type=service", vec!["C-3"]),
            ("is_stocked=true", vec!["B-2"]),
            ("is_stocked=false", vec!["A-1", "C-3"]),
            // Search by part of the SKU or the name, ignoring case.
            ("q=kopi", vec!["B-2"]),
            ("q=c-3", vec!["C-3"]),
            // Jasa, Kopi, Teh.
            ("sort=name", vec!["C-3", "B-2", "A-1"]),
            ("sort=-name", vec!["A-1", "B-2", "C-3"]),
            ("sort=-sku&per_page=2&page=2", vec!["A-1"]),
            ("created_after=2999-01-01T00:00:00Z", vec![]),
        ] {
            let path = format!("{ITEMS}?{query}");
            let (_, list) = call(&request, "GET", &path, token, None, None).await;
            assert_eq!(skus(&list), expected, "{query}");
        }

        for query in [
            "status=gone",
            "type=thing",
            "is_stocked=maybe",
            "sort=bogus",
            "created_before=yesterday",
            "per_page=500",
        ] {
            let path = format!("{ITEMS}?{query}");
            let (status, _) = call(&request, "GET", &path, token, None, None).await;
            assert_eq!(status, 400, "{query}");
        }
    })
    .await;
}
