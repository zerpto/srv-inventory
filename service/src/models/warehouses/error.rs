/// Why a warehouse was refused.
#[derive(Debug, PartialEq, Eq)]
pub enum WarehouseError {
    /// Another warehouse of the tenant already uses the code.
    CodeTaken,
}
