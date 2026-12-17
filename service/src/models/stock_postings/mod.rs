//! Stock movements of other services' documents.
//!
//! Fulfillment's goods receipts and deliveries, applied through
//! `StockPostings/PostStockMovements`: all lines of one source or none, at
//! most once per source. Each applied source keeps its request and its
//! answer, so a retry gets the first answer back.

mod format_cost;
mod in_first_order;
mod lock_source;
mod model;
mod new_posting;
mod outcome;
mod posted_movement;
mod posting_line;
mod posting_source;
mod shortage;
mod stored_line;

pub use format_cost::format_cost;
pub use new_posting::NewPosting;
pub use outcome::PostingOutcome;
pub use posted_movement::PostedMovement;
pub use posting_line::PostingLine;
pub use posting_source::PostingSource;
pub use shortage::Shortage;

pub use super::_entities::stock_postings::{ActiveModel, Column, Entity, Model};
