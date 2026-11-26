use sea_orm::prelude::Decimal;
use serde::{Deserialize, Serialize};

use super::{ItemError, NewUnit, Price};

/// An alternative unit of an item, as stored in the `units` column. Its
/// prices are in the item's `currency`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AltUnit {
    pub unit: String,
    pub factor: Decimal,
    pub sales_price: Option<Decimal>,
    pub purchase_price: Option<Decimal>,
}

impl AltUnit {
    /// `unit` ready to store, its prices checked against `base_currency`.
    pub(super) fn in_currency(
        base_currency: Option<&str>,
        unit: NewUnit,
    ) -> Result<Self, ItemError> {
        Ok(Self {
            unit: unit.unit,
            factor: unit.factor,
            sales_price: Price::amount_in(base_currency, unit.sales_price)?,
            purchase_price: Price::amount_in(base_currency, unit.purchase_price)?,
        })
    }
}
