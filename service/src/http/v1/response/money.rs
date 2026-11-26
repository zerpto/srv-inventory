use sea_orm::prelude::Decimal;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::helpers::format_amount;

/// A standalone amount (`Money` in the API contract).
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct Money {
    pub amount: String,
    pub currency: String,
}

impl Money {
    #[must_use]
    pub fn new(amount: &Decimal, currency: &str) -> Self {
        Self {
            amount: format_amount(amount),
            currency: currency.to_string(),
        }
    }
}
