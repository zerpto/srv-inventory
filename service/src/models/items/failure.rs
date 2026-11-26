use loco_rs::model::{ModelError, ModelResult};
use sea_orm::{DbErr, SqlErr};

use super::ItemError;

/// Either a refused input or a failed query, so `?` can carry both.
pub(super) enum Failure {
    Item(ItemError),
    Db(ModelError),
}

impl Failure {
    /// The two failures apart again, as the model's public methods return
    /// them.
    pub(super) fn split<T>(result: Result<T, Self>) -> ModelResult<Result<T, ItemError>> {
        match result {
            Ok(value) => Ok(Ok(value)),
            Err(Self::Item(err)) => Ok(Err(err)),
            Err(Self::Db(err)) => Err(err),
        }
    }

    /// A failed insert or update. The only unique index a client can hit is
    /// the one on `(tenant_id, sku)`, which decides between requests that race
    /// for an SKU.
    pub(super) fn from_write(err: DbErr) -> Self {
        if matches!(err.sql_err(), Some(SqlErr::UniqueConstraintViolation(_))) {
            Self::Item(ItemError::SkuTaken)
        } else {
            Self::from(err)
        }
    }
}

impl From<ItemError> for Failure {
    fn from(err: ItemError) -> Self {
        Self::Item(err)
    }
}

impl From<ModelError> for Failure {
    fn from(err: ModelError) -> Self {
        Self::Db(err)
    }
}

impl From<DbErr> for Failure {
    fn from(err: DbErr) -> Self {
        Self::Db(err.into())
    }
}
