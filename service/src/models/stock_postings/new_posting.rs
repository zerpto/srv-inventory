use chrono::NaiveDate;
use uuid::Uuid;

use super::{PostingLine, PostingSource};

/// The movements of one source document, already checked for shape.
#[derive(Debug, Clone)]
pub struct NewPosting {
    pub source: PostingSource,
    /// The caller's document.
    pub source_id: Uuid,
    pub date: NaiveDate,
    pub warehouse_id: Uuid,
    /// Applied in this order. At most 500; may be empty.
    pub lines: Vec<PostingLine>,
}
