//! This service's HTTP API, one directory per version. The error type, response
//! envelope, paging, id encoding and the session extractor come from
//! `zerpto_core::http`; the id prefixes are in [`ids`].

pub mod ids;
pub mod manifest;
pub mod v1;
