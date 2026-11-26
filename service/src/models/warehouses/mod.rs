//! The places where stock is kept.

mod address_columns;
mod changes;
mod error;
mod model;
mod new_warehouse;
mod status;

pub use changes::WarehouseChanges;
pub use error::WarehouseError;
pub use new_warehouse::NewWarehouse;
pub use status::WarehouseStatus;

pub use super::_entities::warehouses::{ActiveModel, Column, Entity, Model};
