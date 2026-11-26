//! Stand-ins for the outside world, on the ports `config/test.yaml` points at:
//! IAM's `Authorization` and `Tenants` (18814) and reference-data's `Regions`
//! (18815), signed tokens for a caller, and how a test calls the API.

mod authorization;
mod call;
mod regions;
mod tenants;
mod token;

pub use authorization::AuthorizationStub;
pub use call::call;
pub use regions::{RegionsStub, DISTRICT, PROVINCE};
pub use token::{token_for, token_without_tenant};
