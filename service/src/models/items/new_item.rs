use uuid::Uuid;

use super::{ItemType, NewUnit, Price};

/// An item to add, already checked for shape.
#[derive(Debug)]
pub struct NewItem {
    pub sku: String,
    pub name: String,
    pub description: Option<String>,
    pub item_type: ItemType,
    pub unit: String,
    pub units: Vec<NewUnit>,
    pub is_stocked: bool,
    pub default_warehouse_id: Option<Uuid>,
    pub sales_price: Option<Price>,
    pub purchase_price: Option<Price>,
    /// Accounting's account, stored without being checked.
    pub sales_account_id: Option<Uuid>,
    /// Accounting's account, stored without being checked.
    pub purchase_account_id: Option<Uuid>,
    /// As sent: any value is refused until tax rates can be checked.
    pub tax_rate_id: Option<String>,
}
