use crate::models::address::Address;

/// A warehouse to add: the input already checked for shape, and the address
/// already checked by reference-data.
#[derive(Debug)]
pub struct NewWarehouse {
    pub code: String,
    pub name: String,
    pub address: Option<Address>,
}
