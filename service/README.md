# Zerpto inventory service

The inventory microservice of Zerpto. It owns what you hold and where: the item
catalogue, warehouses, stock levels and movements, adjustments, transfers, the
inventory settings, and the stock reports (inventory valuation, stock card). Rust
on [Loco](https://loco.rs), with everything shared across services in the
`zerpto-core` crate. Agents and
contributors: read [AGENTS.md](AGENTS.md) first.

This is `service/`: run its commands from here. The frontend is in
[`../federation`](../federation); the Docker image is described in the
[root README](../README.md).

## REST contract

The API this service implements is specified in
[`contract.openapi/specs/services/inventory.yaml`](../../contract.openapi/specs/services/inventory.yaml).
The spec is the source of truth: change it first, then the code. Implemented so
far: items and warehouses (below). Nothing else of it is. Stock levels and
movements exist as tables, filled only by the gRPC stock postings of
fulfillment (see "gRPC served to other services"); no REST endpoint reads
them yet.

## Items

`GET`/`POST /v1/catalog/items` and `GET`/`PATCH`/`DELETE
/v1/catalog/items/{id}`, ported from the monolith (`/v1/items` there). Reading
needs `zerpto.inventory.items.read` or `.manage`; changing needs `.manage`.

- The list takes `page`, `per_page`, `sort` (`sku` by default, `name`,
  `created_at`; `-` for descending), `status`, `type`, `is_stocked`, `q` (part of
  the SKU or name), `created_after` and `created_before`. A bad value is a `400`.
- `POST` takes an `Idempotency-Key` (24 hours, per tenant). The `sku` is unique
  in the tenant, archived items included.
- `PATCH` changes only the fields sent; `units` replaces the whole list. `null`
  clears `description`, `default_warehouse_id`, the two prices and the two
  accounts.
- A `factor` is above zero with at most two decimals (the gRPC contract's
  scale), and is answered with two.
- `default_warehouse_id` must be an active warehouse of the tenant. It is checked
  when it is sent; archiving the warehouse later leaves the item as it is.
- A price must be in the tenant's base currency, asked of IAM only when a write
  sends a price (of the item or of a unit): `503` when IAM cannot answer, `403`
  when it does not know the tenant. The currency is stored with the item, so
  reading asks nothing of IAM. IAM does not let a base currency change.
- `sales_account_id` and `purchase_account_id` only have to be well-formed `acc-`
  ids; they are stored without asking accounting.
- Any `tax_rate_id` is refused, and it is always `null` in answers.
- `DELETE` archives. Items are never deleted.
- Field rules (`sku`, `name`, `type`, units, prices, malformed ids) answer `422`
  with `details`; `409` is a taken SKU; the other refusals are a `422` with a
  message only.

| Not built yet | Detail |
| --- | --- |
| `unknown_account`, `account_not_postable` for a well-formed account id | Accounting is not asked (`Accounts/BatchGetAccounts`). Only the shape of the id is checked |
| Tax rates | No `tax_rate_id` can be checked, so each is `unknown_tax_rate`, as in the monolith. There is no column for it |
| `409 item_has_stock` on `DELETE` | `DELETE` archives without a check. Stock levels now exist (`models/stock_levels/`); add the check in `models/items/model.rs` (`archive`) |
| `unit_locked` on `PATCH` | There is no stock or document here, so the base unit can always change |
| Average cost in the API | `items.average_cost` is kept (folded by goods receipt postings) but no REST answer shows it yet |

## Warehouses

`GET`/`POST /v1/inventory/warehouses` and `GET`/`PATCH`/`DELETE
/v1/inventory/warehouses/{id}`, ported from the monolith. Reading needs
`zerpto.inventory.warehouses.read` or `.manage`; changing needs `.manage`.

- `POST` takes an `Idempotency-Key` (24 hours, per tenant). The `code` is unique
  in the tenant, archived warehouses included, and never changes.
- An address is checked and filled by reference-data when it is saved, and stored
  with the region's plain UUID. Reading asks nothing of other services.
- `PATCH` replaces the whole address. It cannot remove one.
- `DELETE` archives. Warehouses are never deleted.
- Errors carry no `code` on the wire (`zerpto-core`'s envelope): clients go by the
  HTTP status, `409` being a taken code. Field rules (`code`, `name`, a malformed
  `address.region_id`) answer `422` with `details`; the other address refusals are
  a `422` with a message only.

| Not built yet | Detail |
| --- | --- |
| `409 warehouse_not_empty` on `DELETE` | The spec refuses to archive a warehouse that still holds stock. `DELETE` archives without a check, as the monolith does. Stock levels now exist; add it in `models/warehouses/model.rs` (`archive`) |

## Extension

`inventory` is a first-party IAM extension that each company can enable or disable. Its manifest,
[`../manifest.yaml`](../manifest.yaml), is the only copy and declares the
`inventory.*` permissions this service checks (listed in [AGENTS.md](AGENTS.md)). This service serves it at
`/manifest.yaml` (`src/http/manifest.rs`).

## Ports

| What | Port | Setting |
|---|---|---|
| HTTP (REST `/v1`, health probes) | `4014` | `PORT` |
| gRPC (service to service) | `5014` | `GRPC_PORT` |

Every Zerpto service has its own pair, so all of them run side by side (Kong
gateway is `4000`; see the table in the monorepo README). The frontend is on
`3014`. Peer services are reached through the `*_GRPC_URL` variables, which
default to the peer's gRPC port.

## Run it

Postgres and Redis must be running (and NATS when events are on), with the
database of `DATABASE_URL` created.

```sh
cargo loco start --server-and-worker       # HTTP on :4014, gRPC on :5014
curl localhost:4014/_health                # {"ok":true}
```

Health probes are Loco's built-ins: `/_ping` and `/_health` (the process is up) and
`/_readiness` (also pings Postgres, Redis and the cache; `503` when one is down).
They use Loco's plain `{"ok": bool}` body, not the `/v1` envelope.

Needs `protoc` (`brew install protobuf`). Config is in `config/*.yaml` and every
value comes from an env var, so nothing is hard-coded per machine. Put local values
in a `.env` file (copy `.env.example`); it is read at startup and real environment
variables win over it.

| Variable | Used for |
|---|---|
| `DATABASE_URL` | This service's own Postgres database |
| `JWT_SECRET` | Token check; identical in every service |
| `REDIS_URL` | Queue jobs and (production) the idempotency cache |
| `IAM_GRPC_URL` | Permission checks against the IAM service, and the tenant's base currency |
| `REFERENCE_DATA_GRPC_URL` | Address checks against the reference-data service |
| `EVENTS_ENABLED`, `NATS_URL` | Event streaming (off by default in development) |
| `SENTRY_DSN` | Error reporting (off when empty) |
| `WEB_APP_URL` | CORS origin of the web app |

## Service dependencies

The gRPC contracts live in `contract.proto`; peers are reached through the
`*_GRPC_URL` variables (see the Ports table for their defaults). The calls of the
frontend in [`../federation`](../federation) are listed here too. Keep both
tables current when a call is added or removed.

Events: none. The service publishes no event and consumes none. Items,
warehouses and stock postings have no event in the monolith or in
`contract.event` (which defines no `inventory` event), and the manifest
declares no topic. Fulfillment publishes `goods_receipt.posted` and
`delivery.posted` itself, with the movements this service answered.

### Services that depend on this service

Who calls or listens to this service, and what they need from it. "Not built"
means this service does not serve it yet, whatever the caller has done.

| Service | Communication | What it needs | Status now |
| --- | --- | --- | --- |
| IAM | HTTP `GET /manifest.yaml`, served by this service on port `4014` | The extension's manifest, when it is registered (and on refresh): the `inventory.*` permissions and the Items, Overview and Warehouses menu entries | Stub: served, but `inventory` is not registered in IAM |
| web.app | Module Federation (`/mf/mf-manifest.json` from [`../federation`](../federation)) | The screens under `/inventory`: items (`/inventory/items`) and warehouses included | Stub: served, but shown only once the extension is registered and enabled (`web.app`'s own `/catalog/items` and warehouse pages are removed) |
| web.app | HTTP `GET /v1/inventory/warehouses` | Warehouse pickers and names on its own receipt, delivery, adjustment, transfer, RFQ and report screens, and its setup status | Wired: served here (`web.app` reaches it through the gateway) |
| web.app | HTTP `GET /v1/catalog/items`, `GET /v1/catalog/items/{id}`, `POST /v1/catalog/items` | Item pickers, names and prices on its document line editors and lookups, quick item creation, and its setup status | Not built on the caller's side: served here, but `web.app` still calls the monolith's `/v1/items` |
| Order | gRPC `zerpto.inventory.v1` `Items/BatchGetItems` | On order create, on `PATCH` when `lines` name items, and on sales order confirm: items exist and are active, their purchase or sales account, and whether they are stocked | Wired on this side (`src/grpc/items.rs`); the order service already calls it |
| Order | gRPC `zerpto.inventory.v1` `Stock/BatchGetStockOnHand` | On sales order confirm, for stocked items: quantity on hand, for `insufficient_stock` | Wired on this side (`src/grpc/stock.rs`); the order service already calls it. Stock only comes from fulfillment's postings so far |
| Fulfillment | gRPC `zerpto.inventory.v1` `Warehouses/GetWarehouse` | The warehouse of a goods receipt or delivery exists and is not archived | Wired (`src/grpc/warehouses.rs`); fulfillment calls it (`src/grpc/peers/warehouse.rs`) |
| Fulfillment | gRPC `zerpto.inventory.v1` `Items/BatchGetItems` | The items of receipt and delivery lines | Wired (`src/grpc/items.rs`); fulfillment calls it (`src/grpc/peers/items.rs`) |
| Fulfillment | gRPC `zerpto.inventory.v1` `StockPostings/PostStockMovements` | On goods receipt and delivery confirm: move the stock, update average cost on receipts, refuse on insufficient stock, and return the cost of each movement | Wired (`src/grpc/stock_postings.rs`, `models/stock_postings/`); fulfillment calls it (`src/grpc/peers/post_stock_movements.rs`) |
| Accounting | _TBD_ (no contract) | Per the REST spec, stocked expense and income lines move stock and book to the inventory settings' accounts; `StockSourceType` has no value for them | Not built: mechanism not decided |

### Services this service depends on

What this service and its frontend need from other services. The frontend's
calls go through the host's `apiFetch`.

| Affected endpoint | Service needed | Communication | Reason | Status now |
| --- | --- | --- | --- | --- |
| `GET`/`POST /v1/catalog/items`, `GET`/`PATCH`/`DELETE /v1/catalog/items/{id}`, `GET`/`POST /v1/inventory/warehouses`, `GET`/`PATCH`/`DELETE /v1/inventory/warehouses/{id}` | IAM | gRPC `zerpto.iam.v1` `Authorization/Authorize` (through `zerpto-core`, `IAM_GRPC_URL`) | Permission checks, on every request; `503` when IAM cannot answer | Wired |
| `POST /v1/catalog/items`, `PATCH /v1/catalog/items/{id}` (when the body sets a price) | IAM | gRPC `zerpto.iam.v1` `Tenants/GetTenant` (`IAM_GRPC_URL`) | `currency_mismatch`: prices are in the tenant's base currency; `503` when IAM cannot answer, `403` for a tenant it does not know | Wired (`src/grpc/tenants.rs`) |
| `POST /v1/inventory/warehouses`, `PATCH /v1/inventory/warehouses/{id}` (when the body has an `address`) | Reference data | gRPC `zerpto.referencedata.v1` `Regions/ResolveAddress` (`REFERENCE_DATA_GRPC_URL`) | `unknown_region`, `region_required`, `region_too_shallow`, `country_required`, and the region fields of the address; `503` when it cannot answer | Wired (`src/grpc/regions.rs`) |
| All item and warehouse endpoints and screens | IAM | The shared JWT (`JWT_SECRET`); no call | The caller and the `tenant_id` come from IAM's access token | Wired |
| Item screens under `/inventory/items` | Inventory (this service) | HTTP `GET`/`POST /v1/catalog/items`, `GET`/`PATCH`/`DELETE /v1/catalog/items/{id}` | Listing, showing and changing items | Wired |
| Item form and detail screens | Inventory (this service) | HTTP `GET /v1/inventory/warehouses` | The default warehouse: dropdown and name. Skipped without the permission to view warehouses | Wired |
| Item form and detail screens | Accounting | HTTP `GET /v1/accounting/accounts` | The sales and purchase account dropdowns and names | Wired in the frontend; no deployed backend |
| Item list, form and detail screens | Tax | HTTP `GET /v1/tax-rates` | The tax rate dropdown and names | Wired in the frontend; no deployed backend |
| Item form screens | IAM | HTTP `GET /v1/iam/tenant` | The base currency the prices are sent in | Wired |
| Screens `/inventory/warehouses/new`, `/inventory/warehouses/{id}/edit` | Reference data | HTTP `GET /v1/ref/regions`, `GET /v1/ref/regions/{id}?include=parent...` | The address dropdowns, and rebuilding them when editing | Wired |
| Screens under `/inventory` | web.app | The extension host contract of `web.ui` (`apiFetch`, `navigate`, `Link`, `permissions`, theme and the side panel's CSS variables) | Loading and showing the screens, signing their requests | Stub: `web.app` shows them once the extension is registered and enabled |
| Menu entries and permissions of `inventory` | IAM | Extension registration of [`../manifest.yaml`](../manifest.yaml) | Without it IAM grants no `inventory.*` permission and shows no menu entry | Not built: not registered |
| `POST /v1/catalog/items`, `PATCH /v1/catalog/items/{id}`, `POST /v1/inventory/adjustments`, `PATCH /v1/inventory/settings` | Accounting | gRPC `zerpto.accounting.v1` `Accounts/BatchGetAccounts` (contract exists) | `unknown_account`, `account_not_postable`; item account ids are stored unchecked | Not built |
| `POST /v1/inventory/adjustments/{id}/confirm` | Accounting | gRPC `zerpto.accounting.v1` `Periods/GetPeriodForDate` (contract exists) | `period_closed` | Not built |
| `POST /v1/inventory/adjustments/{id}/confirm` | Accounting | _TBD_ (no contract) | Book the difference and learn `journal_entry_id` | Not built |
| `GET /v1/reports/inventory-valuation` | Accounting | _TBD_ | The spec says `total` equals the inventory account's balance; how that is kept true is not decided | Not built |
| `POST /v1/catalog/items`, `PATCH /v1/catalog/items/{id}` | Tax | _TBD_ (no contract) | `unknown_tax_rate`: every `tax_rate_id` is refused until it can be checked | Not built |
| `GET /v1/reports/inventory-valuation` and other report amounts in the tenant's base currency | IAM | gRPC `zerpto.iam.v1` `Tenants/GetTenant` (contract exists) | The report's `currency` | Not built |
| _TBD_ (`PATCH /v1/catalog/items/{id}`) | _TBD_ (services whose documents use items) | _TBD_ | `unit_locked`: the base unit cannot change once the item is on a posted document | Not built |

## gRPC served to other services

The contracts are in `contract.proto`, `proto/zerpto/inventory/v1/`; the proto
comments are authoritative and this is their summary. `Items/BatchGetItems`
(`src/grpc/items.rs`), `Warehouses/GetWarehouse` (`src/grpc/warehouses.rs`),
`Stock/BatchGetStockOnHand` (`src/grpc/stock.rs`) and
`StockPostings/PostStockMovements` (`src/grpc/stock_postings.rs`) are served,
with the health service.

For all of them: ids are plain UUIDs and `tenant_id` is explicit. An unknown id
is a normal answer, not a gRPC error; status codes are for infrastructure
failures (callers fail closed), except that a `PostStockMovements` request
breaking a field rule is answered `INVALID_ARGUMENT`. Money, quantities and
factors are decimal strings.

### `Items/BatchGetItems`

- Served. Read only, from live data. At most 500 ids, without duplicates; more
  than 500 is `INVALID_ARGUMENT`, and a repeated id is answered once.
- A malformed id (a prefixed one included) is left out like an unknown one.
- One entry per id the tenant has, in any order; others are left out. Archived
  items are returned with `ITEM_STATUS_ARCHIVED`.
- `Item` carries: `item_id`, `status`, `purchase_account_id`,
  `sales_account_id`, `is_stocked`, `sku`, `name`, `description`, `item_type`,
  `unit`, `units`, `default_warehouse_id`, `sales_price`, `purchase_price`,
  `tax_rate_id`, `created_at`, `updated_at`. Optional values are absent when
  the item has none; `tax_rate_id` is always absent for now.
- `units` excludes the base unit; `factor` has two decimals and is above zero.
  An absent unit price means the base price times `factor`. Money amounts have
  two decimals and an ISO 4217 currency.

### `Stock/BatchGetStockOnHand`

- Served. Read only, from live data. At most 500 ids, without duplicates.
- Quantity summed over all warehouses, two decimals, possibly negative. Open
  orders are not subtracted.
- At most one entry per item; an item with no stock or unknown to the tenant is
  left out and counts as zero. A malformed id (or tenant id) is left out too;
  more than 500 ids is `INVALID_ARGUMENT`.

### `Warehouses/GetWarehouse`

- Served. Read only, from live data.
- `status` is active, archived or not found. `warehouse` (id, code, name,
  address if given, `created_at`) is set for active and archived only.
- A malformed id (a prefixed one included) is answered as not found.

### `StockPostings/PostStockMovements`

- Served (`src/grpc/stock_postings.rs` reads the request,
  `models/stock_postings/` applies it). Applies all movements of one source document to one warehouse, or none, and
  for a receipt updates average cost.
- Idempotency: `(tenant_id, source_type, source_id)` is applied at most once,
  also under concurrent calls. The same request again changes nothing and returns
  the first response, however stock has moved since, so the request and the
  response must be stored.
- Source conflict: a different date, warehouse or lines for an applied source
  changes nothing and answers `SOURCE_CONFLICT`.
- Every outcome other than `POSTED` changes and records nothing, so the same
  source can be posted later.
- Request: source type not unspecified; `date` is `YYYY-MM-DD` and the
  accounting period is not checked here; at most 500 lines, applied in order, not
  split over calls; an item may repeat; an empty list is accepted and moves
  nothing. Quantity is in the base unit, two decimals, signed, never zero:
  positive only on a goods receipt, negative only on a delivery.
- An archived warehouse is accepted.
- Lines of items that are not stocked move nothing and are not an error.
- Average cost: `unit_cost` (receipt only, must be absent on a delivery; before
  tax, tenant base currency, four decimals rounded half to even, never negative)
  is folded into the item's average cost over the quantity held in all warehouses
  before that line. Absent leaves the average unchanged.
- `POSTED`: one movement per line of a stocked item, in request order, with the
  signed quantity (two decimals), `unit_cost` (four decimals; the cost sent on a
  receipt, the average at posting time on a delivery) and `value` = quantity
  times unit cost (two decimals, half to even, same sign). Both are absent when
  there is no cost.
- Refusals: `INSUFFICIENT_STOCK` (the warehouse holds too little; one shortage
  per item, with the total requested over all its lines, positive, and the
  quantity on hand), `UNKNOWN_WAREHOUSE`, `UNKNOWN_ITEM` (lists
  `unknown_item_ids`). Each detail list is set only for its own outcome.

How it is built:

- Checked in this order: field rules (`INVALID_ARGUMENT`: a malformed or
  prefixed id, tenant included, an unspecified source type, a date that is not
  `YYYY-MM-DD`, more than 500 lines, a zero or wrongly signed quantity, more
  than two decimals, a `unit_cost` on a delivery, a negative one or more than
  four decimals); then an applied source (replay or `SOURCE_CONFLICT`); then
  the warehouse; then the items (unknown ones in the order they first appear);
  then, on a delivery, the stock of each stocked item over all its lines.
- One transaction. It first takes a Postgres advisory lock on
  `(tenant_id, source_type, source_id)`, so calls for one source run one after
  the other and the second replays what the first committed; the unique index
  on `stock_postings` is the last guard. It then locks the request's items
  (`SELECT ... FOR UPDATE`, in id order), under which the on-hand check, the
  average-cost fold and the balance change of each item happen. Anything else
  that changes stock (adjustments, transfers, when ported) must take the same
  item locks.
- A refusal rolls back, so nothing is recorded. `POSTED` writes the balances
  (`stock_levels`), one ledger row per stocked line (`stock_movements`, type
  `receipt` or `delivery`, with `running_quantity` and `unit_cost`) and one
  `stock_postings` row holding the request (date, warehouse, lines written in
  a fixed form, so `"10"` and `"10.00"` are the same quantity) and the answer.
- Average cost: ported from the monolith (`items.average_cost`, four decimals,
  `ROUND` in Postgres). When the tenant holds nothing (or less) of the item
  before the line, the average becomes the line's cost. A delivery is valued at
  the average; an item whose average is still zero answers no `unit_cost` and
  no `value`, as the monolith's adjustments did.

## The HTTP layer

Every endpoint lives under `src/http/<version>/` in three folders, and the
pieces they use come from `zerpto_core::http`:

```
src/http/v1/
  requests/     what the client sends, with validate()
  response/     what the service returns (DTOs)
  controllers/  handlers: parse, call a model method, render
  routing.rs    which handler answers which path
```

Warehouses are the example to copy when adding an endpoint (items follow the
same steps):

| Step | File |
| --- | --- |
| Response DTO: derives `TS`, ids leave in their prefixed form | `response/warehouses.rs` |
| Request body: `validator` rules on the fields (shared ones in `zerpto_core::validation::rules`; a rule that spans fields is one struct-level `schema` rule), taken as `ValidatedJson`, then `into_domain()` trims it into what the model takes | `requests/warehouses.rs` |
| Controller: check who is calling (`caller::authorize`), call the model, render with `json(status, data, meta)` | `controllers/warehouses.rs` |
| Route: one `Routes` per controller, with the `with_request_id` layer so errors quote the request id | `routing.rs` |

Rules that need the database, such as uniqueness, belong on the model
(`models/warehouses/`). Calls to other services stay outside database
transactions. Declare each new file in its folder's `mod.rs`; a handler that is
not routed returns 404.

### What the client sees

Success is always `{ "data": ..., "meta": {...} }`. Errors are always
`{ "error": { "message", "request_id" } }`, plus `details` (a list of
`{field, message}`) on a failed validation (`422`); there is no `code` or
`field`, so clients go by the HTTP status. Build errors with `Problem::bad_request`, `unauthorized`, `forbidden`,
`not_found`, `conflict` or `unprocessable`. Any other error (a database failure,
for instance) becomes a generic `500 internal_error`, is logged and goes to
Sentry with the request id.

### Lists and paging

```rust
Query(paging): Query<Paging>,     // ?page=2&per_page=25 (default 25, max 100)
uri: Uri,
// ...
let page = warehouses::Model::list(&ctx.db, tenant_id, &paging.resolve()?).await?;
Ok(json(
    StatusCode::OK,
    page.page.iter().map(Warehouse::from).collect::<Vec<_>>(),
    PageListMeta { pagination: PagePagination::new(&page.meta, &uri) },
))
```

For long or fast-changing lists use `CursorPaging` (`?limit=&cursor=`) and
`CursorListMeta` instead. `meta.pagination` carries `self`, `first`, `prev`,
`next` and `last` links.

### Ids

Inside the service, an id is a plain UUIDv7. Over HTTP it is prefixed:
`whs-0191a3c2-...`. Encode with `ApiIds::new(PREFIX).encode(&id)`, decode with
`ApiIds::new(PREFIX).require(text)?` (a wrong prefix or a malformed id is a `404`).
This service defines its own prefixes (listed in [AGENTS.md](AGENTS.md)); they
are unique across all services.

### Other helpers

- **Create endpoints that must not run twice:** `idempotency::IdempotencyKey`
  (`from_headers`, `recall`, `remember`) (the `Idempotency-Key` header, kept 24 hours).
- **PATCH bodies:** `Nullable<T>` tells a missing field from `null` from a value.
- **Query-string dates and timestamps:** `filters::QueryParam::new(value, name, code).timestamp()` / `.date()`.
- **Money and quantity:** strings, never floats; see `helpers::{format_amount,
  format_price, format_quantity, parse_amount}`.

### Testing an endpoint

Request tests boot the app against the test Postgres (`config/test.yaml`, which
recreates the database on each run). See `tests/requests/health.rs`, which checks the built-in probes:

```rust
request::<App, _, _>(|request, _ctx| async move {
    let response = request.get("/_health").await;
    assert_eq!(response.status_code(), 200);
}).await;
```

Endpoints that need a signed-in caller need a token signed with the test
`JWT_SECRET` (Loco reads it as base64), and stand-ins for the services called over
gRPC: see `tests/requests/support/` (IAM on `18814`, reference-data on `18815`),
`tests/requests/items/` and `tests/requests/warehouses/`.

## More

- [AGENTS.md](AGENTS.md): architecture, rules and every building block (events,
  queue jobs, scheduler, relay, Sentry).
- [Loco documentation](https://loco.rs/docs/)
