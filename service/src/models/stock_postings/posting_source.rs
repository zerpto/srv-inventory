use crate::models::stock_movements::{MovementType, SourceType};

/// The kind of document a stock posting is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PostingSource {
    /// Adds stock, and may bring a unit cost.
    GoodsReceipt,
    /// Takes stock, valued at the average cost.
    Delivery,
}

impl PostingSource {
    /// Whether its movements add stock (they take it otherwise).
    #[must_use]
    pub const fn adds_stock(self) -> bool {
        matches!(self, Self::GoodsReceipt)
    }

    /// The `source_type` of the posting and of its movements.
    #[must_use]
    pub const fn source_type(self) -> SourceType {
        match self {
            Self::GoodsReceipt => SourceType::GoodsReceipt,
            Self::Delivery => SourceType::Delivery,
        }
    }

    /// The `type` of its movements.
    #[must_use]
    pub const fn movement_type(self) -> MovementType {
        match self {
            Self::GoodsReceipt => MovementType::Receipt,
            Self::Delivery => MovementType::Delivery,
        }
    }
}
