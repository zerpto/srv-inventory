use loco_rs::app::AppContext;
use uuid::Uuid;

use crate::requests::support::{token_for, AuthorizationStub};

/// A signed-in user of a fresh tenant holding both warehouse permissions,
/// while the IAM stand-in is alive.
pub struct Owner {
    pub token: String,
    _authorization: AuthorizationStub,
}

impl Owner {
    pub fn sign_in(ctx: &AppContext) -> Self {
        let (user, tenant) = (Uuid::now_v7(), Uuid::now_v7());
        let authorization = AuthorizationStub::start(&[(
            user,
            &[
                "zerpto.inventory.warehouses.read",
                "zerpto.inventory.warehouses.manage",
            ],
        )]);
        Self {
            token: token_for(ctx, user, tenant),
            _authorization: authorization,
        }
    }
}
