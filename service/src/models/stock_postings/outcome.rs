use uuid::Uuid;

use super::{PostedMovement, Shortage};

/// What became of a stock posting. Everything but `Posted` changed and
/// recorded nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PostingOutcome {
    /// Applied, by this call or an earlier identical one: one movement per
    /// line of a stocked item, in request order.
    Posted(Vec<PostedMovement>),
    /// The warehouse holds too little; one shortage per item, in the order
    /// the items first appear.
    InsufficientStock(Vec<Shortage>),
    /// The tenant has no such warehouse.
    UnknownWarehouse,
    /// The tenant does not have these items, in the order they first appear.
    UnknownItem(Vec<Uuid>),
    /// The source was already applied with a different date, warehouse or
    /// lines.
    SourceConflict,
}
