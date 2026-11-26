use loco_rs::app::AppContext;
use uuid::Uuid;

use crate::requests::support::{token_for, AuthorizationStub};

/// A signed-in user of a fresh tenant, whose base currency is IDR, holding the
/// item and warehouse permissions while the IAM stand-in is alive.
pub struct Owner {
    pub token: String,
    _iam: AuthorizationStub,
}

impl Owner {
    pub fn sign_in(ctx: &AppContext) -> Self {
        let (user, tenant) = (Uuid::now_v7(), Uuid::now_v7());
        let iam = AuthorizationStub::with_tenants(
            &[(
                user,
                &[
                    "zerpto.inventory.items.manage",
                    "zerpto.inventory.warehouses.manage",
                ],
            )],
            &[(tenant, "IDR")],
        );
        Self {
            token: token_for(ctx, user, tenant),
            _iam: iam,
        }
    }
}
