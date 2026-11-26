use crate::models::address::Address;

/// A change to a warehouse. The code never changes. A new address replaces
/// the whole old one.
#[derive(Debug, Default)]
pub struct WarehouseChanges {
    pub name: Option<String>,
    pub address: Option<Address>,
}
