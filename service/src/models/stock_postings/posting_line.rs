use sea_orm::prelude::Decimal;
use uuid::Uuid;

/// One movement asked for, already checked for shape.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostingLine {
    pub item_id: Uuid,
    /// Signed, in the item's base unit, at most two decimals, never zero:
    /// positive on a goods receipt, negative on a delivery.
    pub quantity: Decimal,
    /// Goods receipts only: what one unit cost, at most four decimals, never
    /// negative. Folded into the item's average cost.
    pub unit_cost: Option<Decimal>,
}
