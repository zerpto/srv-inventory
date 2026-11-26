use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_inventory::app::App;

use super::{
    add::add,
    call::{call, WAREHOUSES},
};
use crate::requests::support::{token_for, token_without_tenant, AuthorizationStub};

#[tokio::test]
#[serial]
async fn permissions_and_tenant_isolation() {
    request::<App, _, _>(|request, ctx| async move {
        let (owner, reader, manager, other) = (
            Uuid::now_v7(),
            Uuid::now_v7(),
            Uuid::now_v7(),
            Uuid::now_v7(),
        );
        let _authorization = AuthorizationStub::start(&[
            (owner, &["zerpto.inventory.warehouses.manage"]),
            (reader, &["zerpto.inventory.warehouses.read"]),
            (manager, &["zerpto.inventory.warehouses.manage"]),
            (other, &["zerpto.inventory.items.manage"]),
        ]);
        let tenant = Uuid::now_v7();
        let owner_token = token_for(&ctx, owner, tenant);
        let warehouse = add(
            &request,
            &owner_token,
            json!({"code": "WH-1", "name": "Gudang 1"}),
        )
        .await;
        let path = format!("{WAREHOUSES}/{}", warehouse["id"].as_str().unwrap());

        // `.read` reads but changes nothing.
        let reader_token = token_for(&ctx, reader, tenant);
        let (status, _) = call(&request, "GET", &path, &reader_token, None, None).await;
        assert_eq!(status, 200);
        for (method, target, body) in [
            (
                "POST",
                WAREHOUSES.to_string(),
                Some(json!({"code": "X", "name": "Gudang"})),
            ),
            ("PATCH", path.clone(), Some(json!({"name": "Gudang"}))),
            ("DELETE", path.clone(), None),
        ] {
            let (status, _) = call(&request, method, &target, &reader_token, body, None).await;
            assert_eq!(status, 403, "{method} {target}");
        }

        // `.manage` alone reads and writes, but only in its own tenant, where
        // the same code is free.
        let manager_token = token_for(&ctx, manager, Uuid::now_v7());
        let (status, list) =
            call(&request, "GET", WAREHOUSES, &manager_token, None, None).await;
        assert_eq!(status, 200);
        assert_eq!(list["meta"]["pagination"]["total_items"], 0);
        add(
            &request,
            &manager_token,
            json!({"code": "WH-1", "name": "Gudang 1"}),
        )
        .await;
        for (method, body) in [
            ("GET", None),
            ("PATCH", Some(json!({"name": "Gudang"}))),
            ("DELETE", None),
        ] {
            let (status, _) = call(&request, method, &path, &manager_token, body, None).await;
            assert_eq!(status, 404, "{method}");
        }

        // No warehouse permission at all.
        let other_token = token_for(&ctx, other, tenant);
        let (status, _) = call(&request, "GET", WAREHOUSES, &other_token, None, None).await;
        assert_eq!(status, 403);

        // No tenant yet.
        let new_token = token_without_tenant(&ctx, Uuid::now_v7());
        let (status, _) = call(&request, "GET", WAREHOUSES, &new_token, None, None).await;
        assert_eq!(status, 403);
    })
    .await;
}
