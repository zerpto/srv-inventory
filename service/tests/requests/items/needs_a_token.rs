use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use zerpto_inventory::app::App;

use super::call::ITEMS;

#[tokio::test]
#[serial]
async fn every_item_endpoint_needs_a_token() {
    request::<App, _, _>(|request, _ctx| async move {
        let one = format!("{ITEMS}/itm-00000000-0000-0000-0000-000000000000");
        assert_eq!(request.get(ITEMS).await.status_code(), 401);
        let body = json!({"sku": "S-1", "name": "Barang", "type": "goods"});
        assert_eq!(request.post(ITEMS).json(&body).await.status_code(), 401);
        assert_eq!(request.get(&one).await.status_code(), 401);
        assert_eq!(
            request.patch(&one).json(&json!({})).await.status_code(),
            401
        );
        assert_eq!(request.delete(&one).await.status_code(), 401);
    })
    .await;
}
