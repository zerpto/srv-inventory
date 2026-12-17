use std::collections::HashSet;

use uuid::Uuid;

/// `ids` without repeats, in the order they first appear.
pub(super) fn in_first_order(ids: impl Iterator<Item = Uuid>) -> Vec<Uuid> {
    let mut seen = HashSet::new();
    ids.filter(|id| seen.insert(*id)).collect()
}
