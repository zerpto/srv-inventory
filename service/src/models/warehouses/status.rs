/// Whether a warehouse can take new documents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WarehouseStatus {
    Active,
    /// Kept for its history: warehouses are never deleted.
    Archived,
}

impl WarehouseStatus {
    /// The value stored in the `status` column and shown by the API.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Archived => "archived",
        }
    }

    /// The status `value` names; `None` for anything else.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        [Self::Active, Self::Archived]
            .into_iter()
            .find(|status| status.as_str() == value)
    }
}
