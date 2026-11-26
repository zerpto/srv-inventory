use loco_rs::testing::prelude::*;
use serial_test::serial;
use zerpto_inventory::app::App;

use super::{
    add::simple,
    call::{call, ITEMS},
    owner::Owner,
};

#[tokio::test]
#[serial]
async fn the_same_idempotency_key_creates_one_item() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let body = simple("S-1", "Barang 1");
        let (_, first) = call(
            &request,
            "POST",
            ITEMS,
            &owner.token,
            Some(body.clone()),
            Some("k-1"),
        )
        .await;
        let (status, again) = call(
            &request,
            "POST",
            ITEMS,
            &owner.token,
            Some(body),
            Some("k-1"),
        )
        .await;
        assert_eq!(status, 201, "{again}");
        assert_eq!(again["data"]["id"], first["data"]["id"]);
        let (_, list) = call(&request, "GET", ITEMS, &owner.token, None, None).await;
        assert_eq!(list["meta"]["pagination"]["total_items"], 1);
    })
    .await;
}
