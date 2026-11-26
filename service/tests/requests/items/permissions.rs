use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_inventory::app::App;

use super::{
    add::{add, simple},
    call::{call, ITEMS},
};
use crate::requests::support::{token_for, token_without_tenant, AuthorizationStub};

#[tokio::test]
#[serial]
async fn permissions_and_tenant_isolation() {
    request::<App, _, _>(|request, ctx| async move {
        let (reader, manager, other) = (Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7());
        let _authorization = AuthorizationStub::start(&[
            (reader, &["zerpto.inventory.items.read"]),
            (manager, &["zerpto.inventory.items.manage"]),
            (other, &["zerpto.inventory.warehouses.manage"]),
        ]);
        let tenant = Uuid::now_v7();
        let manager_token = token_for(&ctx, manager, tenant);
        let item = add(&request, &manager_token, simple("S-1", "Barang 1")).await;
        let path = format!("{ITEMS}/{}", item["id"].as_str().unwrap());

        // `.read` reads but changes nothing.
        let reader_token = token_for(&ctx, reader, tenant);
        let (status, _) = call(&request, "GET", &path, &reader_token, None, None).await;
        assert_eq!(status, 200);
        for (method, target, body) in [
            ("POST", ITEMS.to_string(), Some(simple("X", "Barang"))),
            ("PATCH", path.clone(), Some(json!({"name": "Barang"}))),
            ("DELETE", path.clone(), None),
        ] {
            let (status, _) = call(&request, method, &target, &reader_token, body, None).await;
            assert_eq!(status, 403, "{method} {target}");
        }

        // Another tenant sees nothing of this one, and the same SKU is free.
        let stranger = token_for(&ctx, manager, Uuid::now_v7());
        let (status, list) = call(&request, "GET", ITEMS, &stranger, None, None).await;
        assert_eq!(status, 200);
        assert_eq!(list["meta"]["pagination"]["total_items"], 0);
        add(&request, &stranger, simple("S-1", "Barang 1")).await;
        for (method, body) in [
            ("GET", None),
            ("PATCH", Some(json!({"name": "Barang"}))),
            ("DELETE", None),
        ] {
            let (status, _) = call(&request, method, &path, &stranger, body, None).await;
            assert_eq!(status, 404, "{method}");
        }

        // No item permission at all.
        let other_token = token_for(&ctx, other, tenant);
        let (status, _) = call(&request, "GET", ITEMS, &other_token, None, None).await;
        assert_eq!(status, 403);

        // No tenant yet.
        let new_token = token_without_tenant(&ctx, Uuid::now_v7());
        let (status, _) = call(&request, "GET", ITEMS, &new_token, None, None).await;
        assert_eq!(status, 403);
    })
    .await;
}
