use sea_orm::prelude::Decimal;

/// A unit cost as the contracts write it: four decimals, rounded half to
/// even.
#[must_use]
pub fn format_cost(cost: &Decimal) -> String {
    format!("{:.4}", cost.round_dp(4))
}
