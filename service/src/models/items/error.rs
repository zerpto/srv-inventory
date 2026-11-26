/// Why an item was refused.
#[derive(Debug, PartialEq, Eq)]
pub enum ItemError {
    /// Another item of the tenant already uses the SKU.
    SkuTaken,
    /// There are no tax rates yet, so any tax rate id is unknown.
    UnknownTaxRate,
    /// The default warehouse does not exist in the tenant or is archived.
    UnknownWarehouse,
    /// A unit repeats the base unit or another unit of the item.
    InvalidUnits,
    /// A service cannot be stocked.
    StockRequiresGoods,
    /// A price is not in the tenant's base currency.
    CurrencyMismatch,
}
