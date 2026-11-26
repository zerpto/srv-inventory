use uuid::Uuid;
use zerpto_core::http::nullable::Nullable;

use super::{ItemType, NewUnit, Price};

/// A change to an item. Only what is present changes; `Nullable::Null` clears
/// a value, and `units` replaces the whole list.
#[derive(Debug, Default)]
pub struct ItemChanges {
    pub sku: Option<String>,
    pub name: Option<String>,
    pub description: Nullable<String>,
    pub item_type: Option<ItemType>,
    pub unit: Option<String>,
    pub units: Option<Vec<NewUnit>>,
    pub is_stocked: Option<bool>,
    pub default_warehouse_id: Nullable<Uuid>,
    pub sales_price: Nullable<Price>,
    pub purchase_price: Nullable<Price>,
    pub sales_account_id: Nullable<Uuid>,
    pub purchase_account_id: Nullable<Uuid>,
    pub tax_rate_id: Nullable<String>,
}
