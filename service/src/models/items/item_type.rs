/// Goods or a service. Only goods can be stocked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemType {
    Goods,
    Service,
}

impl ItemType {
    /// The value stored in the `item_type` column and shown by the API.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Goods => "goods",
            Self::Service => "service",
        }
    }

    /// The type `value` names; `None` for anything else.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        [Self::Goods, Self::Service]
            .into_iter()
            .find(|item_type| item_type.as_str() == value)
    }
}
