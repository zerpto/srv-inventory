use chrono::{DateTime, Utc};

use super::{ItemStatus, ItemType};

/// What to leave out of a list.
#[derive(Debug, Default)]
pub struct Filter {
    pub status: Option<ItemStatus>,
    pub item_type: Option<ItemType>,
    pub is_stocked: Option<bool>,
    /// Matches part of the SKU or the name, ignoring case.
    pub q: Option<String>,
    pub created_after: Option<DateTime<Utc>>,
    pub created_before: Option<DateTime<Utc>>,
}
