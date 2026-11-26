//! A postal address as a warehouse stores it.
//!
//! Regions belong to the reference-data service. It checks an address against
//! the region tree (`grpc::regions::resolve`) and answers with the region
//! fields; [`Address::complete`] merges that answer with what the person typed.

mod error;
mod input;
mod resolved;
mod stored;

pub use error::AddressError;
pub use input::AddressInput;
pub use resolved::Resolved;
pub use stored::Address;
