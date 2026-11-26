use sea_orm::{prelude::Decimal, ActiveValue};
use uuid::Uuid;

use super::{ActiveModel, AltUnit, ItemType};

/// An item's details once they are checked one by one, ready to store.
pub(super) struct Fields {
    pub sku: String,
    pub name: String,
    pub description: Option<String>,
    pub item_type: ItemType,
    pub unit: String,
    pub units: Vec<AltUnit>,
    pub is_stocked: bool,
    pub default_warehouse_id: Option<Uuid>,
    pub currency: Option<String>,
    pub sales_price: Option<Decimal>,
    pub purchase_price: Option<Decimal>,
    pub sales_account_id: Option<Uuid>,
    pub purchase_account_id: Option<Uuid>,
}

impl Fields {
    /// Writes every detail into `item`.
    pub(super) fn assign_to(self, item: &mut ActiveModel) {
        item.sku = ActiveValue::set(self.sku);
        item.name = ActiveValue::set(self.name);
        item.description = ActiveValue::set(self.description);
        item.item_type = ActiveValue::set(self.item_type.as_str().to_string());
        item.unit = ActiveValue::set(self.unit);
        item.units = ActiveValue::set(serde_json::json!(self.units));
        item.is_stocked = ActiveValue::set(self.is_stocked);
        item.default_warehouse_id = ActiveValue::set(self.default_warehouse_id);
        item.currency = ActiveValue::set(self.currency);
        item.sales_price = ActiveValue::set(self.sales_price);
        item.purchase_price = ActiveValue::set(self.purchase_price);
        item.sales_account_id = ActiveValue::set(self.sales_account_id);
        item.purchase_account_id = ActiveValue::set(self.purchase_account_id);
    }
}
