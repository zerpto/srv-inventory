//! Serves `zerpto.inventory.v1.Items`.

use std::time::SystemTime;

use sea_orm::{prelude::Decimal, DatabaseConnection};
use tonic::{Request, Response, Status};
use zerpto_core::helpers::format_amount;
use zerpto_proto::inventory::v1::{
    items_server::Items, BatchGetItemsRequest, BatchGetItemsResponse, Item, ItemStatus, ItemType,
    ItemUnit, Money,
};

use super::parse_id::parse_id;
use crate::models::items;

/// The most ids one request may ask about.
const MAX_ITEM_IDS: usize = 500;

fn money(amount: Option<Decimal>, currency: Option<&str>) -> Option<Money> {
    amount.zip(currency).map(|(amount, currency)| Money {
        amount: format_amount(&amount),
        currency: currency.to_string(),
    })
}

/// A stored item as the contract describes it.
fn describe(item: items::Model) -> Item {
    let units = item.alt_units();
    let currency = item.currency.as_deref();
    let status = if item.status == items::ItemStatus::Archived.as_str() {
        ItemStatus::Archived
    } else {
        ItemStatus::Active
    };
    let item_type = match items::ItemType::parse(&item.item_type) {
        Some(items::ItemType::Goods) => ItemType::Goods,
        Some(items::ItemType::Service) => ItemType::Service,
        None => ItemType::Unspecified,
    };
    Item {
        item_id: item.id.to_string(),
        status: status.into(),
        purchase_account_id: item.purchase_account_id.map(|id| id.to_string()),
        sales_account_id: item.sales_account_id.map(|id| id.to_string()),
        is_stocked: item.is_stocked,
        units: units
            .into_iter()
            .map(|unit| ItemUnit {
                factor: format_amount(&unit.factor),
                sales_price: money(unit.sales_price, currency),
                purchase_price: money(unit.purchase_price, currency),
                unit: unit.unit,
            })
            .collect(),
        sales_price: money(item.sales_price, currency),
        purchase_price: money(item.purchase_price, currency),
        sku: item.sku,
        name: item.name,
        description: item.description,
        item_type: item_type.into(),
        unit: Some(item.unit),
        default_warehouse_id: item.default_warehouse_id.map(|id| id.to_string()),
        // No item has a tax rate yet.
        tax_rate_id: None,
        created_at: Some(SystemTime::from(item.created_at).into()),
        updated_at: Some(SystemTime::from(item.updated_at).into()),
    }
}

/// An unknown or malformed id is left out of the answer. A request for more
/// than 500 ids is `INVALID_ARGUMENT`; a failed query is `INTERNAL`.
pub struct ItemsService {
    db: DatabaseConnection,
}

impl ItemsService {
    #[must_use]
    pub const fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[tonic::async_trait]
impl Items for ItemsService {
    async fn batch_get_items(
        &self,
        request: Request<BatchGetItemsRequest>,
    ) -> Result<Response<BatchGetItemsResponse>, Status> {
        let request = request.into_inner();
        if request.item_ids.len() > MAX_ITEM_IDS {
            return Err(Status::invalid_argument(
                "item_ids must hold at most 500 ids",
            ));
        }
        let Some(tenant_id) = parse_id(&request.tenant_id) else {
            return Ok(Response::new(BatchGetItemsResponse { items: Vec::new() }));
        };
        let ids = request
            .item_ids
            .iter()
            .filter_map(|id| parse_id(id))
            .collect();
        let found = items::Model::find_many_in_tenant(&self.db, tenant_id, ids)
            .await
            .map_err(|err| {
                tracing::error!(error = %err, "batch_get_items query failed");
                Status::internal("The items could not be read.")
            })?;
        Ok(Response::new(BatchGetItemsResponse {
            items: found.into_iter().map(describe).collect(),
        }))
    }
}
