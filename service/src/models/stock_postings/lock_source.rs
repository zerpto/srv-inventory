use loco_rs::prelude::*;

use super::PostingSource;

/// Takes the transaction-scoped advisory lock of one source document, so two
/// calls for the same source run one after the other: the second sees what
/// the first committed and replays it. The unique index on
/// `(tenant_id, source_type, source_id)` stays as the last guard.
///
/// # Errors
///
/// When the statement fails.
pub(super) async fn lock_source<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    source: PostingSource,
    source_id: Uuid,
) -> Result<(), DbErr> {
    // Only UUIDs and a fixed name go into the statement.
    db.execute_unprepared(&format!(
        "SELECT pg_advisory_xact_lock(hashtextextended('inventory-stock-posting:{tenant_id}:{}:{source_id}', 0))",
        source.source_type().as_str()
    ))
    .await?;
    Ok(())
}
