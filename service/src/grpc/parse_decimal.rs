use sea_orm::prelude::Decimal;

/// Reads a decimal string as the contracts write them.
///
/// Digits with an optional fraction of at most `scale` decimals (more is
/// accepted only when the extra ones are zeros, as
/// `zerpto_core::helpers::parse_amount` does), and a leading `-` only when
/// `signed`. No `+`, exponent or spaces. `None` for anything else.
#[must_use]
pub fn parse_decimal(text: &str, scale: u32, signed: bool) -> Option<Decimal> {
    let digits = match text.strip_prefix('-') {
        Some(rest) if signed => rest,
        Some(_) => return None,
        None => text,
    };
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    let well_formed = !whole.is_empty()
        && !digits.ends_with('.')
        && whole.chars().all(|c| c.is_ascii_digit())
        && fraction.chars().all(|c| c.is_ascii_digit());
    if !well_formed {
        return None;
    }
    let value: Decimal = text.parse().ok()?;
    (value == value.round_dp(scale)).then_some(value)
}
