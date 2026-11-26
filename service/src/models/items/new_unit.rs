use sea_orm::prelude::Decimal;

use super::Price;

/// An alternative unit as the client sends it.
#[derive(Debug, Clone)]
pub struct NewUnit {
    pub unit: String,
    /// How many base units one of this unit holds; above zero.
    pub factor: Decimal,
    pub sales_price: Option<Price>,
    pub purchase_price: Option<Price>,
}
