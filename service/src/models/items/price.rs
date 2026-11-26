use sea_orm::prelude::Decimal;

use super::ItemError;

/// A price as the client sends it: an amount in a currency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Price {
    pub amount: Decimal,
    /// ISO 4217 code, upper case.
    pub currency: String,
}

impl Price {
    /// The amount of `price`, which must be in `base_currency`, the tenant's.
    /// Without a known base currency every price is refused.
    pub(super) fn amount_in(
        base_currency: Option<&str>,
        price: Option<Self>,
    ) -> Result<Option<Decimal>, ItemError> {
        match price {
            None => Ok(None),
            Some(price) if base_currency == Some(price.currency.as_str()) => Ok(Some(price.amount)),
            Some(_) => Err(ItemError::CurrencyMismatch),
        }
    }
}
