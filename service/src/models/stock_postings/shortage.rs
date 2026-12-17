use sea_orm::prelude::Decimal;
use uuid::Uuid;

/// An item the warehouse holds too little of for a delivery.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shortage {
    pub item_id: Uuid,
    /// What the request takes of the item over all its lines, positive.
    pub requested: Decimal,
    /// What the warehouse holds; it can be negative.
    pub on_hand: Decimal,
}
