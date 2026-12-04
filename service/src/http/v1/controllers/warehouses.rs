use axum::{
    extract::State,
    http::{HeaderMap, StatusCode, Uri},
};
use loco_rs::prelude::*;
use uuid::Uuid;
use zerpto_core::{
    helpers::json,
    http::{
        envelope::{EmptyMeta, PageListMeta, PagePagination},
        idempotency::IdempotencyKey,
        ids::ApiIds,
        paging::Paging,
        problem::{ApiResult, Problem},
        session::CurrentSession,
    },
    validation::ValidatedJson,
};

use super::caller::authorize;
use crate::{
    grpc::regions,
    http::{
        ids::WAREHOUSE,
        v1::{
            requests::warehouses::{
                CreateWarehouseRequest, ListWarehousesQuery, UpdateWarehouseRequest,
            },
            response::warehouses::Warehouse,
        },
    },
    models::{
        address::{Address, AddressError, AddressInput},
        warehouses::{self, WarehouseError},
    },
};

/// Reading warehouses needs either permission. The keys are the ones
/// inventory's manifest declares (`../federation/manifest.yaml`).
const READ: [&str; 2] = [
    "zerpto.inventory.warehouses.read",
    "zerpto.inventory.warehouses.manage",
];
/// Changing warehouses needs `zerpto.inventory.warehouses.manage`.
const MANAGE: [&str; 1] = ["zerpto.inventory.warehouses.manage"];

fn warehouse_problem(err: &WarehouseError) -> Problem {
    match err {
        WarehouseError::CodeTaken => Problem::conflict(
            "code_taken",
            "Another warehouse in this tenant already uses this code.",
        )
        .field("code"),
    }
}

fn address_problem(err: &AddressError) -> Problem {
    match err {
        AddressError::UnknownRegion => {
            Problem::unprocessable("unknown_region", "This region does not exist.")
                .field("address.region_id")
        }
        AddressError::RegionRequired => Problem::unprocessable(
            "region_required",
            "Pick a region for this country; its address cannot be typed by hand.",
        )
        .field("address.region_id"),
        AddressError::RegionTooShallow => Problem::unprocessable(
            "region_too_shallow",
            "Pick a region deeper in the hierarchy for this country.",
        )
        .field("address.region_id"),
        AddressError::CountryRequired => Problem::unprocessable(
            "country_required",
            "An address without a region needs a valid country code.",
        )
        .field("address.country"),
    }
}

/// Has reference-data check the address, when the body has one. Call it
/// outside any database transaction.
async fn resolve_address(
    ctx: &AppContext,
    input: Option<AddressInput>,
) -> Result<Option<Address>, Problem> {
    let Some(input) = input else {
        return Ok(None);
    };
    regions::resolve(ctx, input)
        .await?
        .map(Some)
        .map_err(|err| address_problem(&err))
}

/// The tenant's warehouse an API id names, or `404`.
async fn find(ctx: &AppContext, tenant_id: Uuid, id: &str) -> Result<warehouses::Model, Problem> {
    let id = ApiIds::new(WAREHOUSE).require(id)?;
    warehouses::Model::find_in_tenant(&ctx.db, tenant_id, id)
        .await?
        .ok_or_else(|| Problem::not_found("No such warehouse."))
}

fn render(status: StatusCode, warehouse: &warehouses::Model) -> Response {
    json(status, Warehouse::from(warehouse), EmptyMeta::default())
}

/// `GET /v1/inventory/warehouses`: the warehouses by code, archived ones
/// included unless filtered out.
///
/// # Errors
///
/// `403` without the permission to see warehouses, `400` for a bad filter or
/// page. Fails too when the list cannot be loaded.
#[debug_handler]
pub async fn list(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    uri: Uri,
    Query(filter): Query<ListWarehousesQuery>,
    Query(paging): Query<Paging>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, &READ).await?;
    let pagination = paging.resolve()?;
    let status = filter.into_domain()?;
    let page = warehouses::Model::list_for_tenant(&ctx.db, tenant_id, status, &pagination).await?;
    Ok(json(
        StatusCode::OK,
        page.page.iter().map(Warehouse::from).collect::<Vec<_>>(),
        PageListMeta {
            pagination: PagePagination::new(&page.meta, &uri),
        },
    ))
}

/// `POST /v1/inventory/warehouses`: add an empty, active warehouse. With an
/// `Idempotency-Key`, a retry returns the same warehouse.
///
/// # Errors
///
/// `403` without the permission to manage warehouses, `409` for a taken code,
/// `422` for invalid input or a refused address, `503` when the permission or
/// the address cannot be checked.
#[debug_handler]
pub async fn create(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    ValidatedJson(body): ValidatedJson<CreateWarehouseRequest>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, &MANAGE).await?;

    let caller = tenant_id.to_string();
    let key = IdempotencyKey::from_headers(&headers, "inventory.warehouses", &caller)?;
    if let Some(key) = &key {
        if let Some(id) = key.recall(&ctx).await? {
            if let Ok(id) = Uuid::parse_str(&id) {
                if let Some(warehouse) =
                    warehouses::Model::find_in_tenant(&ctx.db, tenant_id, id).await?
                {
                    return Ok(render(StatusCode::CREATED, &warehouse));
                }
            }
        }
    }

    // Answered before reference-data is asked; the insert still guards a race.
    if warehouses::Model::code_taken(&ctx.db, tenant_id, body.trimmed_code()).await? {
        return Err(warehouse_problem(&WarehouseError::CodeTaken));
    }
    let address = resolve_address(&ctx, body.address_input()).await?;
    let warehouse =
        warehouses::Model::create_in_tenant(&ctx.db, tenant_id, body.into_domain(address))
            .await?
            .map_err(|err| warehouse_problem(&err))?;
    if let Some(key) = &key {
        key.remember(&ctx, &warehouse.id.to_string()).await?;
    }
    Ok(render(StatusCode::CREATED, &warehouse))
}

/// `GET /v1/inventory/warehouses/{id}`
///
/// # Errors
///
/// `403` without the permission to see warehouses, `404` when the tenant has
/// no such warehouse.
#[debug_handler]
pub async fn show(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, &READ).await?;
    let warehouse = find(&ctx, tenant_id, &id).await?;
    Ok(render(StatusCode::OK, &warehouse))
}

/// `PATCH /v1/inventory/warehouses/{id}`: rename or move. The code is fixed.
///
/// # Errors
///
/// `403` without the permission to manage warehouses, `404` when the tenant
/// has no such warehouse, `422` for invalid input or a refused address, `503`
/// when the permission or the address cannot be checked.
#[debug_handler]
pub async fn update(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
    ValidatedJson(body): ValidatedJson<UpdateWarehouseRequest>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, &MANAGE).await?;
    let warehouse = find(&ctx, tenant_id, &id).await?;
    let address = resolve_address(&ctx, body.address_input()).await?;
    let warehouse = warehouse.apply(&ctx.db, body.into_domain(address)).await?;
    Ok(render(StatusCode::OK, &warehouse))
}

/// `DELETE /v1/inventory/warehouses/{id}`: archive the warehouse. Warehouses
/// are never deleted, because stock movements keep their history.
///
/// # Errors
///
/// `403` without the permission to manage warehouses, `404` when the tenant
/// has no such warehouse.
#[debug_handler]
pub async fn archive(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, &MANAGE).await?;
    find(&ctx, tenant_id, &id).await?.archive(&ctx.db).await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}
