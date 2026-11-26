use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_inventory::app::App;

use super::{
    add::simple,
    call::{call, price, ITEMS},
};
use crate::requests::support::{token_for, AuthorizationStub};

#[tokio::test]
#[serial]
async fn a_price_of_a_tenant_iam_does_not_know_is_refused() {
    request::<App, _, _>(|request, ctx| async move {
        let user = Uuid::now_v7();
        let _iam = AuthorizationStub::with_tenants(
            &[(user, &["zerpto.inventory.items.manage"])],
            &[],
        );
        let token = token_for(&ctx, user, Uuid::now_v7());

        let mut priced = simple("S-1", "Barang 1");
        priced["sales_price"] = price("5");
        let (status, resp) = call(&request, "POST", ITEMS, &token, Some(priced), None).await;
        assert_eq!(status, 403, "{resp}");
        let (_, list) = call(&request, "GET", ITEMS, &token, None, None).await;
        assert_eq!(list["meta"]["pagination"]["total_items"], 0);
    })
    .await;
}
