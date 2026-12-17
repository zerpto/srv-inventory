use chrono::NaiveDate;
use sea_orm::prelude::Decimal;
use uuid::Uuid;

use super::{MovementType, SourceType};

/// A change to what a warehouse holds of an item, to be written to the ledger
/// once the balance has been updated.
#[derive(Debug)]
pub struct Movement {
    pub tenant_id: Uuid,
    pub item_id: Uuid,
    pub warehouse_id: Uuid,
    pub date: NaiveDate,
    pub movement_type: MovementType,
    /// Signed: positive adds stock.
    pub quantity: Decimal,
    pub source_type: SourceType,
    /// The plain UUID of the document, which may be another service's.
    pub source_id: Uuid,
    /// What one unit is valued at, when there is a cost.
    pub unit_cost: Option<Decimal>,
}
