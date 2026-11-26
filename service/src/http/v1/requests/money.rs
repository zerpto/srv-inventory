use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::ValidationError;
use zerpto_core::{helpers::parse_amount, validation::failure};

use crate::models::items::Price;

/// A standalone amount (`Money` in the API contract).
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
pub struct MoneyRequest {
    pub amount: String,
    pub currency: String,
}

impl MoneyRequest {
    /// The currency code as it will be compared and stored.
    fn currency_code(&self) -> String {
        self.currency.trim().to_uppercase()
    }

    /// The field rule: a non-negative amount with at most two decimals, in a
    /// currency written as three letters. Whether it is the tenant's currency
    /// is the model's question.
    ///
    /// # Errors
    ///
    /// `invalid_price` or `invalid_currency`.
    pub fn check(&self) -> Result<(), ValidationError> {
        if parse_amount(&self.amount).is_none() {
            return Err(failure(
                "invalid_price",
                "A price is a non-negative decimal with at most two decimals.",
            ));
        }
        let code = self.currency_code();
        if code.len() != 3 || !code.chars().all(|c| c.is_ascii_uppercase()) {
            return Err(failure(
                "invalid_currency",
                "Currency must be a three-letter ISO 4217 code.",
            ));
        }
        Ok(())
    }

    /// The price of a checked body; `None` only for an unreadable amount.
    #[must_use]
    pub fn into_domain(self) -> Option<Price> {
        let currency = self.currency_code();
        parse_amount(&self.amount).map(|amount| Price { amount, currency })
    }
}
