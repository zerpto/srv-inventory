use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_inventory::app::App;

use super::call::{call, WAREHOUSES};
use crate::requests::support::token_for;

#[tokio::test]
#[serial]
async fn permissions_that_cannot_be_checked_are_refused() {
    request::<App, _, _>(|request, ctx| async move {
        // No IAM stand-in is running.
        let token = token_for(&ctx, Uuid::now_v7(), Uuid::now_v7());
        let (status, _) = call(&request, "GET", WAREHOUSES, &token, None, None).await;
        assert_eq!(status, 503);
    })
    .await;
}
