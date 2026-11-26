use axum::middleware::from_fn;
use loco_rs::prelude::*;
use zerpto_core::http::problem::with_request_id;

use super::controllers::{items, warehouses};

/// Every `/v1` route group of this service.
///
/// Mounted in `App::routes` with `AppRoutes::add_routes`. A group has one
/// prefix, so each controller gets its own `Routes`, with the request-id layer
/// so errors quote it.
///
/// Health checks are not here: Loco's `/_health`, `/_ping` and `/_readiness`
/// are mounted by `AppRoutes::with_default_routes()`.
#[must_use]
pub fn routes() -> Vec<Routes> {
    vec![
        Routes::new()
            .prefix("/v1/catalog/items")
            .add("/", get(items::list))
            .add("/", post(items::create))
            .add("/{id}", get(items::show))
            .add("/{id}", patch(items::update))
            .add("/{id}", delete(items::archive))
            .layer(from_fn(with_request_id)),
        Routes::new()
            .prefix("/v1/inventory/warehouses")
            .add("/", get(warehouses::list))
            .add("/", post(warehouses::create))
            .add("/{id}", get(warehouses::show))
            .add("/{id}", patch(warehouses::update))
            .add("/{id}", delete(warehouses::archive))
            .layer(from_fn(with_request_id)),
    ]
}
