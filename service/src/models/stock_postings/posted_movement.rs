use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// One applied movement as it is answered, and stored so that a repeated
/// call gets the same answer. Amounts are kept as the strings sent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostedMovement {
    pub item_id: Uuid,
    /// Signed, two decimals.
    pub quantity: String,
    /// Four decimals: the cost sent on a receipt, the average cost at posting
    /// time on a delivery. `None` when there is no cost.
    pub unit_cost: Option<String>,
    /// `quantity` times `unit_cost`, two decimals, half to even.
    pub value: Option<String>,
}
