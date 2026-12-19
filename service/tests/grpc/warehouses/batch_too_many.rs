use loco_rs::testing::prelude::*;
use serial_test::serial;
use tonic::Code;
use uuid::Uuid;
use zerpto_inventory::app::App;

use super::ask_many::ask_many;

#[tokio::test]
#[serial]
async fn more_than_100_ids_are_refused() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7().to_string();
    let ids: Vec<String> = (0..101).map(|_| Uuid::now_v7().to_string()).collect();

    let status = ask_many(db, &tenant, &ids).await.expect_err("too many");
    assert_eq!(status.code(), Code::InvalidArgument);
    assert!(ask_many(db, &tenant, &ids[..100]).await.is_ok());
}
