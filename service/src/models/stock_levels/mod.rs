//! What each warehouse holds of each item: one balance per item and
//! warehouse, changed only together with a movement in the ledger
//! (`stock_movements`).

mod model;

pub use super::_entities::stock_levels::{ActiveModel, Column, Entity, Model};
