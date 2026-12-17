/// What kind of change a movement is, as the REST contract's `type` names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MovementType {
    Receipt,
    Delivery,
    Adjustment,
    TransferIn,
    TransferOut,
}

impl MovementType {
    /// The value stored in the `movement_type` column and shown by the API.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Receipt => "receipt",
            Self::Delivery => "delivery",
            Self::Adjustment => "adjustment",
            Self::TransferIn => "transfer_in",
            Self::TransferOut => "transfer_out",
        }
    }
}
