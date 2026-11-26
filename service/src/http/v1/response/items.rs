use chrono::{DateTime, Utc};
use sea_orm::prelude::Decimal;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;
use zerpto_core::{helpers::format_amount, http::ids::ApiIds};

use super::money::Money;
use crate::{
    http::ids::{ACCOUNT, ITEM, WAREHOUSE},
    models::items::{self, AltUnit},
};

fn money(amount: Option<Decimal>, currency: Option<&str>) -> Option<Money> {
    amount
        .zip(currency)
        .map(|(amount, currency)| Money::new(&amount, currency))
}

/// An alternative unit of an item, such as a box of 12 pieces.
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct ItemUnit {
    pub unit: String,
    /// How many base units one of this unit holds, with two decimals.
    pub factor: String,
    /// Left out when the price is the base price times `factor`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub sales_price: Option<Money>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub purchase_price: Option<Money>,
}

impl ItemUnit {
    fn new(unit: AltUnit, currency: Option<&str>) -> Self {
        Self {
            factor: format_amount(&unit.factor),
            sales_price: money(unit.sales_price, currency),
            purchase_price: money(unit.purchase_price, currency),
            unit: unit.unit,
        }
    }
}

/// A product or service in the catalogue (`Item` in the API contract).
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct Item {
    pub id: String,
    pub sku: String,
    pub name: String,
    pub description: Option<String>,
    #[serde(rename = "type")]
    #[ts(rename = "type")]
    pub kind: String,
    /// Base unit: quantities and the prices below are counted in it.
    pub unit: String,
    pub units: Vec<ItemUnit>,
    pub is_stocked: bool,
    pub default_warehouse_id: Option<String>,
    /// Left out until a price is set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub sales_price: Option<Money>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub purchase_price: Option<Money>,
    pub sales_account_id: Option<String>,
    pub purchase_account_id: Option<String>,
    /// Always `null` until tax rates can be checked.
    pub tax_rate_id: Option<String>,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<&items::Model> for Item {
    fn from(item: &items::Model) -> Self {
        let currency = item.currency.as_deref();
        let account = |id: Uuid| ApiIds::new(ACCOUNT).encode(&id);
        Self {
            id: ApiIds::new(ITEM).encode(&item.id),
            sku: item.sku.clone(),
            name: item.name.clone(),
            description: item.description.clone(),
            kind: item.item_type.clone(),
            unit: item.unit.clone(),
            units: item
                .alt_units()
                .into_iter()
                .map(|unit| ItemUnit::new(unit, currency))
                .collect(),
            is_stocked: item.is_stocked,
            default_warehouse_id: item
                .default_warehouse_id
                .map(|id| ApiIds::new(WAREHOUSE).encode(&id)),
            sales_price: money(item.sales_price, currency),
            purchase_price: money(item.purchase_price, currency),
            sales_account_id: item.sales_account_id.map(account),
            purchase_account_id: item.purchase_account_id.map(account),
            tax_rate_id: None,
            status: item.status.clone(),
            created_at: item.created_at.with_timezone(&Utc),
            updated_at: item.updated_at.with_timezone(&Utc),
        }
    }
}
