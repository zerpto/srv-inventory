use serde_json::{json, Value};

pub use crate::requests::support::call;

pub const ITEMS: &str = "/v1/catalog/items";

pub fn price(amount: &str) -> Value {
    json!({"amount": amount, "currency": "IDR"})
}
