use loco_rs::TestServer;
use serde_json::Value;

use super::call::{call, WAREHOUSES};

/// Creates a warehouse and returns its record.
pub async fn add(request: &TestServer, token: &str, body: Value) -> Value {
    let (status, resp) = call(request, "POST", WAREHOUSES, token, Some(body), None).await;
    assert_eq!(status, 201, "{resp}");
    resp["data"].clone()
}
