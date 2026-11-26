use loco_rs::TestServer;
use serde_json::{json, Value};

use super::call::{call, ITEMS};

/// Creates an item and returns its record.
pub async fn add(request: &TestServer, token: &str, body: Value) -> Value {
    let (status, resp) = call(request, "POST", ITEMS, token, Some(body), None).await;
    assert_eq!(status, 201, "{resp}");
    resp["data"].clone()
}

/// The smallest body of a new item.
pub fn simple(sku: &str, name: &str) -> Value {
    json!({"sku": sku, "name": name, "type": "goods"})
}
