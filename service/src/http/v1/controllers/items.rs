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
    grpc::tenants,
    http::{
        ids::ITEM,
        v1::{
            requests::items::{CreateItemRequest, ListItemsQuery, UpdateItemRequest},
            response::items::Item,
        },
    },
    models::items::{self, ItemError},
};

/// Reading items needs either permission. The keys are the ones inventory's
/// manifest declares (`../federation/manifest.yaml`).
const READ: [&str; 2] = [
    "zerpto.inventory.items.read",
    "zerpto.inventory.items.manage",
];
/// Changing items needs `zerpto.inventory.items.manage`.
const MANAGE: [&str; 1] = ["zerpto.inventory.items.manage"];

fn item_problem(err: &ItemError) -> Problem {
    match err {
        ItemError::SkuTaken => Problem::conflict(
            "sku_taken",
            "Another item in this tenant already uses this SKU.",
        )
        .field("sku"),
        ItemError::UnknownTaxRate => {
            Problem::unprocessable("unknown_tax_rate", "This tax rate does not exist.")
                .field("tax_rate_id")
        }
        ItemError::UnknownWarehouse => Problem::unprocessable(
            "unknown_warehouse",
            "This warehouse does not exist or is archived.",
        )
        .field("default_warehouse_id"),
        ItemError::InvalidUnits => Problem::unprocessable(
            "invalid_units",
            "A unit repeats the base unit or another unit of the item.",
        )
        .field("units"),
        ItemError::StockRequiresGoods => {
            Problem::unprocessable("stock_requires_goods", "Only goods can be stocked.")
                .field("is_stocked")
        }
        ItemError::CurrencyMismatch => Problem::unprocessable(
            "currency_mismatch",
            "Prices must be in the tenant's base currency.",
        ),
    }
}

/// Asks IAM for the tenant's base currency, only when a write sends a price.
/// Call it outside any database transaction.
async fn currency_for(
    ctx: &AppContext,
    tenant_id: Uuid,
    sends_price: bool,
) -> Result<Option<String>, Problem> {
    if !sends_price {
        return Ok(None);
    }
    tenants::base_currency(ctx, tenant_id).await.map(Some)
}

/// The tenant's item an API id names, or `404`.
async fn find(ctx: &AppContext, tenant_id: Uuid, id: &str) -> Result<items::Model, Problem> {
    let id = ApiIds::new(ITEM).require(id)?;
    items::Model::find_in_tenant(&ctx.db, tenant_id, id)
        .await?
        .ok_or_else(|| Problem::not_found("No such item."))
}

fn render(status: StatusCode, item: &items::Model) -> Response {
    json(status, Item::from(item), EmptyMeta::default())
}

/// `GET /v1/catalog/items`: the catalogue by SKU unless sorted otherwise,
/// archived items included unless filtered out.
///
/// # Errors
///
/// `403` without the permission to see items, `400` for a bad filter, sort or
/// page. Fails too when the list cannot be loaded.
#[debug_handler]
pub async fn list(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    uri: Uri,
    Query(query): Query<ListItemsQuery>,
    Query(paging): Query<Paging>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, &READ).await?;
    let pagination = paging.resolve()?;
    let (filter, sort) = query.into_domain()?;
    let page =
        items::Model::list_for_tenant(&ctx.db, tenant_id, &filter, sort, &pagination).await?;
    Ok(json(
        StatusCode::OK,
        page.page.iter().map(Item::from).collect::<Vec<_>>(),
        PageListMeta {
            pagination: PagePagination::new(&page.meta, &uri),
        },
    ))
}

/// `POST /v1/catalog/items`: add an item. With an `Idempotency-Key`, a retry
/// returns the same item.
///
/// # Errors
///
/// `403` without the permission to manage items, `409` for a taken SKU, `422`
/// for input that is refused, `503` when the permission or the currency cannot
/// be checked.
#[debug_handler]
pub async fn create(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    ValidatedJson(body): ValidatedJson<CreateItemRequest>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, &MANAGE).await?;
    body.check_type()?;

    let caller = tenant_id.to_string();
    let key = IdempotencyKey::from_headers(&headers, "inventory.items", &caller)?;
    if let Some(key) = &key {
        if let Some(id) = key.recall(&ctx).await? {
            if let Ok(id) = Uuid::parse_str(&id) {
                if let Some(item) = items::Model::find_in_tenant(&ctx.db, tenant_id, id).await? {
                    return Ok(render(StatusCode::CREATED, &item));
                }
            }
        }
    }

    let currency = currency_for(&ctx, tenant_id, body.sends_price()).await?;
    let item =
        items::Model::create_in_tenant(&ctx.db, tenant_id, body.into_domain(), currency.as_deref())
            .await?
            .map_err(|err| item_problem(&err))?;
    if let Some(key) = &key {
        key.remember(&ctx, &item.id.to_string()).await?;
    }
    Ok(render(StatusCode::CREATED, &item))
}

/// `GET /v1/catalog/items/{id}`
///
/// # Errors
///
/// `403` without the permission to see items, `404` when the tenant has no
/// such item.
#[debug_handler]
pub async fn show(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, &READ).await?;
    let item = find(&ctx, tenant_id, &id).await?;
    Ok(render(StatusCode::OK, &item))
}

/// `PATCH /v1/catalog/items/{id}`: change only the fields sent.
///
/// # Errors
///
/// `403` without the permission to manage items, `404` when the tenant has no
/// such item, `409` for a taken SKU, `422` for input that is refused, `503`
/// when the permission or the currency cannot be checked.
#[debug_handler]
pub async fn update(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
    ValidatedJson(body): ValidatedJson<UpdateItemRequest>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, &MANAGE).await?;
    body.check_type()?;
    let item = find(&ctx, tenant_id, &id).await?;
    let currency = currency_for(&ctx, tenant_id, body.sends_price()).await?;
    let item = item
        .apply(&ctx.db, body.into_domain(), currency.as_deref())
        .await?
        .map_err(|err| item_problem(&err))?;
    Ok(render(StatusCode::OK, &item))
}

/// `DELETE /v1/catalog/items/{id}`: archive the item. Items are never
/// deleted, because documents that used them keep pointing to them.
///
/// # Errors
///
/// `403` without the permission to manage items, `404` when the tenant has no
/// such item.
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
