use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{format_cost, PostingLine};
use zerpto_core::helpers::format_amount;

/// A request line as it is stored with an applied posting, written the same
/// way whatever the caller sent ("60" and "60.00" are one quantity), so a
/// repeated request can be told from a different one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct StoredLine {
    pub item_id: Uuid,
    pub quantity: String,
    pub unit_cost: Option<String>,
}

impl From<&PostingLine> for StoredLine {
    fn from(line: &PostingLine) -> Self {
        Self {
            item_id: line.item_id,
            quantity: format_amount(&line.quantity),
            unit_cost: line.unit_cost.as_ref().map(format_cost),
        }
    }
}
