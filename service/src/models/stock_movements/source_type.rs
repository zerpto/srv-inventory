/// The kind of document a movement comes from, as the REST contract's
/// `source_type` names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceType {
    /// Fulfillment's, posted through `StockPostings/PostStockMovements`.
    GoodsReceipt,
    /// Fulfillment's, posted through `StockPostings/PostStockMovements`.
    Delivery,
    StockAdjustment,
    StockTransfer,
    /// A stocked line of an expense.
    Expense,
    /// A stocked line of income.
    Income,
}

impl SourceType {
    /// The value stored in the `source_type` columns and shown by the API.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::GoodsReceipt => "goods_receipt",
            Self::Delivery => "delivery",
            Self::StockAdjustment => "stock_adjustment",
            Self::StockTransfer => "stock_transfer",
            Self::Expense => "expense",
            Self::Income => "income",
        }
    }
}
