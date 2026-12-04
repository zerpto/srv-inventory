use sea_orm::prelude::Decimal;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;
use validator::{Validate, ValidationError};
use zerpto_core::{
    helpers::{non_blank, parse_amount},
    http::{
        envelope::ErrorDetail, filters::QueryParam, ids::ApiIds, nullable::Nullable,
        problem::Problem,
    },
    validation::failure,
};

use super::money::MoneyRequest;
use crate::{
    http::ids::{ACCOUNT, WAREHOUSE},
    models::items::{
        Filter, ItemChanges, ItemStatus, ItemType, NewItem, NewUnit, Sort, DEFAULT_UNIT,
    },
};

const SKU_MAX_LENGTH: usize = 64;
const UNIT_MAX_LENGTH: usize = 20;

fn check_sku(value: &str) -> Result<(), ValidationError> {
    if (1..=SKU_MAX_LENGTH).contains(&value.trim().chars().count()) {
        Ok(())
    } else {
        Err(failure(
            "invalid_sku",
            "SKU must be 1 to 64 characters long.",
        ))
    }
}

fn check_type(value: &str) -> Result<(), Problem> {
    ItemType::parse(value).map(|_| ()).ok_or_else(|| {
        Problem::validation(vec![ErrorDetail {
            field: Some("type".to_string()),
            message: "Type must be `goods` or `service`.".to_string(),
        }])
    })
}

/// The name of a unit that must be given.
fn check_unit(value: &str) -> Result<(), ValidationError> {
    if (1..=UNIT_MAX_LENGTH).contains(&value.trim().chars().count()) {
        Ok(())
    } else {
        Err(failure(
            "invalid_units",
            "A unit is 1 to 20 characters long.",
        ))
    }
}

/// The base unit of a new item, where blank means the default.
fn check_new_base_unit(value: &str) -> Result<(), ValidationError> {
    if value.trim().is_empty() {
        Ok(())
    } else {
        check_unit(value)
    }
}

/// A factor is above zero and has at most two decimals, as the gRPC contract
/// writes it.
fn parse_factor(value: &str) -> Option<Decimal> {
    parse_amount(value).filter(|factor| !factor.is_zero())
}

fn check_factor(value: &str) -> Result<(), ValidationError> {
    parse_factor(value).map(|_| ()).ok_or_else(|| {
        failure(
            "invalid_units",
            "`factor` must be a decimal above zero with at most two decimals.",
        )
    })
}

fn parse_warehouse_id(value: &str) -> Option<Uuid> {
    ApiIds::new(WAREHOUSE).parse(value)
}

fn parse_account_id(value: &str) -> Option<Uuid> {
    ApiIds::new(ACCOUNT).parse(value)
}

fn check_warehouse_id(value: &str) -> Result<(), ValidationError> {
    parse_warehouse_id(value).map(|_| ()).ok_or_else(|| {
        failure(
            "unknown_warehouse",
            "This warehouse does not exist or is archived.",
        )
    })
}

/// Only the shape: whether accounting has the account is not checked yet.
fn check_account_id(value: &str) -> Result<(), ValidationError> {
    parse_account_id(value)
        .map(|_| ())
        .ok_or_else(|| failure("unknown_account", "This is not an account id."))
}

fn check_nullable_warehouse_id(value: &Nullable<String>) -> Result<(), ValidationError> {
    match value {
        Nullable::Value(id) => check_warehouse_id(id),
        Nullable::Missing | Nullable::Null => Ok(()),
    }
}

fn check_nullable_account_id(value: &Nullable<String>) -> Result<(), ValidationError> {
    match value {
        Nullable::Value(id) => check_account_id(id),
        Nullable::Missing | Nullable::Null => Ok(()),
    }
}

fn check_nullable_money(value: &Nullable<MoneyRequest>) -> Result<(), ValidationError> {
    match value {
        Nullable::Value(money) => money.check(),
        Nullable::Missing | Nullable::Null => Ok(()),
    }
}

/// `value` converted; one that converts to nothing clears the field.
fn convert<T, U>(value: Nullable<T>, into: impl FnOnce(T) -> Option<U>) -> Nullable<U> {
    match value {
        Nullable::Missing => Nullable::Missing,
        Nullable::Null => Nullable::Null,
        Nullable::Value(value) => into(value).map_or(Nullable::Null, Nullable::Value),
    }
}

fn units_into_domain(units: Vec<ItemUnitRequest>) -> Vec<NewUnit> {
    units
        .into_iter()
        .filter_map(ItemUnitRequest::into_domain)
        .collect()
}

/// The query of `GET /v1/catalog/items`, besides paging.
#[derive(Debug, Default, Deserialize)]
pub struct ListItemsQuery {
    pub status: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub is_stocked: Option<String>,
    pub q: Option<String>,
    pub sort: Option<String>,
    pub created_after: Option<String>,
    pub created_before: Option<String>,
}

impl ListItemsQuery {
    /// What to list, and in which order.
    ///
    /// # Errors
    ///
    /// `400` for a filter or sort order that cannot be read.
    pub fn into_domain(self) -> Result<(Filter, Sort), Problem> {
        let sort = self.sort.as_deref().map_or_else(
            || Ok(Sort::default()),
            |value| {
                Sort::parse(value).ok_or_else(|| {
                    Problem::bad_request(
                        "invalid_sort",
                        "`sort` must be `sku`, `name` or `created_at`, with `-` in front for descending.",
                    )
                    .field("sort")
                })
            },
        )?;
        let status = self
            .status
            .map(|status| {
                ItemStatus::parse(&status).ok_or_else(|| {
                    Problem::bad_request(
                        "invalid_status",
                        "`status` must be `active` or `archived`.",
                    )
                    .field("status")
                })
            })
            .transpose()?;
        let item_type = self
            .kind
            .map(|kind| {
                ItemType::parse(&kind).ok_or_else(|| {
                    Problem::bad_request("invalid_type", "`type` must be `goods` or `service`.")
                        .field("type")
                })
            })
            .transpose()?;
        let is_stocked = self
            .is_stocked
            .map(|value| {
                value.parse::<bool>().map_err(|_| {
                    Problem::bad_request(
                        "invalid_is_stocked",
                        "`is_stocked` must be `true` or `false`.",
                    )
                    .field("is_stocked")
                })
            })
            .transpose()?;
        let filter = Filter {
            status,
            item_type,
            is_stocked,
            q: self.q,
            created_after: QueryParam::new(
                self.created_after.as_deref(),
                "created_after",
                "invalid_created_after",
            )
            .timestamp()?,
            created_before: QueryParam::new(
                self.created_before.as_deref(),
                "created_before",
                "invalid_created_before",
            )
            .timestamp()?,
        };
        Ok((filter, sort))
    }
}

/// An alternative unit (`ItemUnit` in the API contract).
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct ItemUnitRequest {
    #[validate(custom(function = "check_unit"))]
    pub unit: String,
    #[validate(custom(function = "check_factor"))]
    pub factor: String,
    #[validate(custom(function = "MoneyRequest::check"))]
    #[serde(default)]
    pub sales_price: Option<MoneyRequest>,
    #[validate(custom(function = "MoneyRequest::check"))]
    #[serde(default)]
    pub purchase_price: Option<MoneyRequest>,
}

impl ItemUnitRequest {
    const fn has_price(&self) -> bool {
        self.sales_price.is_some() || self.purchase_price.is_some()
    }

    /// The unit of a checked body; `None` only for an unreadable factor.
    fn into_domain(self) -> Option<NewUnit> {
        let factor = parse_factor(&self.factor)?;
        Some(NewUnit {
            unit: self.unit.trim().to_string(),
            factor,
            sales_price: self.sales_price.and_then(MoneyRequest::into_domain),
            purchase_price: self.purchase_price.and_then(MoneyRequest::into_domain),
        })
    }
}

/// `POST /v1/catalog/items` (`ItemInput` in the API contract).
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct CreateItemRequest {
    #[validate(custom(function = "check_sku"))]
    pub sku: String,
    #[validate(custom(function = "zerpto_core::validation::rules::name"))]
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    /// Checked by [`CreateItemRequest::check_type`], not by the derive: the
    /// derive would name the field `kind` in the error.
    #[serde(rename = "type")]
    #[ts(rename = "type")]
    pub kind: String,
    /// Base unit; defaults to `pcs`.
    #[validate(custom(function = "check_new_base_unit"))]
    #[serde(default)]
    pub unit: Option<String>,
    #[validate(nested)]
    #[serde(default)]
    pub units: Option<Vec<ItemUnitRequest>>,
    #[serde(default)]
    pub is_stocked: Option<bool>,
    #[validate(custom(function = "check_warehouse_id"))]
    #[serde(default)]
    pub default_warehouse_id: Option<String>,
    #[validate(custom(function = "MoneyRequest::check"))]
    #[serde(default)]
    pub sales_price: Option<MoneyRequest>,
    #[validate(custom(function = "MoneyRequest::check"))]
    #[serde(default)]
    pub purchase_price: Option<MoneyRequest>,
    #[validate(custom(function = "check_account_id"))]
    #[serde(default)]
    pub sales_account_id: Option<String>,
    #[validate(custom(function = "check_account_id"))]
    #[serde(default)]
    pub purchase_account_id: Option<String>,
    #[serde(default)]
    pub tax_rate_id: Option<String>,
}

impl CreateItemRequest {
    /// The `type` must be `goods` or `service`. Named `type` in the error,
    /// which the validator derive cannot do for the renamed field.
    ///
    /// # Errors
    ///
    /// `422` naming `type`.
    pub fn check_type(&self) -> Result<(), Problem> {
        check_type(&self.kind)
    }

    /// Whether the item or one of its units has a price, so the tenant's base
    /// currency is needed.
    #[must_use]
    pub fn sends_price(&self) -> bool {
        self.sales_price.is_some()
            || self.purchase_price.is_some()
            || self.units.iter().flatten().any(ItemUnitRequest::has_price)
    }

    /// Trims the checked body into what the model takes.
    #[must_use]
    pub fn into_domain(self) -> NewItem {
        NewItem {
            sku: self.sku.trim().to_string(),
            name: self.name.trim().to_string(),
            description: non_blank(self.description),
            // The field rule has already refused any other value.
            item_type: ItemType::parse(&self.kind).unwrap_or(ItemType::Goods),
            unit: non_blank(self.unit).unwrap_or_else(|| DEFAULT_UNIT.to_string()),
            units: units_into_domain(self.units.unwrap_or_default()),
            is_stocked: self.is_stocked.unwrap_or(false),
            default_warehouse_id: self
                .default_warehouse_id
                .as_deref()
                .and_then(parse_warehouse_id),
            sales_price: self.sales_price.and_then(MoneyRequest::into_domain),
            purchase_price: self.purchase_price.and_then(MoneyRequest::into_domain),
            sales_account_id: self.sales_account_id.as_deref().and_then(parse_account_id),
            purchase_account_id: self
                .purchase_account_id
                .as_deref()
                .and_then(parse_account_id),
            tax_rate_id: self.tax_rate_id,
        }
    }
}

/// `PATCH /v1/catalog/items/{id}` (`ItemUpdate`): only the fields sent change.
/// A field that can be empty is cleared by sending `null`; `units` replaces
/// the whole list.
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct UpdateItemRequest {
    #[validate(custom(function = "check_sku"))]
    #[serde(default)]
    pub sku: Option<String>,
    #[validate(custom(function = "zerpto_core::validation::rules::name"))]
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub description: Nullable<String>,
    /// Checked by [`UpdateItemRequest::check_type`], see [`CreateItemRequest`].
    #[serde(default, rename = "type")]
    #[ts(rename = "type")]
    pub kind: Option<String>,
    #[validate(custom(function = "check_unit"))]
    #[serde(default)]
    pub unit: Option<String>,
    #[validate(nested)]
    #[serde(default)]
    pub units: Option<Vec<ItemUnitRequest>>,
    #[serde(default)]
    pub is_stocked: Option<bool>,
    #[validate(custom(function = "check_nullable_warehouse_id"))]
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub default_warehouse_id: Nullable<String>,
    #[validate(custom(function = "check_nullable_money"))]
    #[serde(default)]
    #[ts(optional, type = "MoneyRequest | null")]
    pub sales_price: Nullable<MoneyRequest>,
    #[validate(custom(function = "check_nullable_money"))]
    #[serde(default)]
    #[ts(optional, type = "MoneyRequest | null")]
    pub purchase_price: Nullable<MoneyRequest>,
    #[validate(custom(function = "check_nullable_account_id"))]
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub sales_account_id: Nullable<String>,
    #[validate(custom(function = "check_nullable_account_id"))]
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub purchase_account_id: Nullable<String>,
    #[serde(default)]
    #[ts(optional, type = "string | null")]
    pub tax_rate_id: Nullable<String>,
}

impl UpdateItemRequest {
    /// A given `type` must be `goods` or `service`; see
    /// [`CreateItemRequest::check_type`].
    ///
    /// # Errors
    ///
    /// `422` naming `type`.
    pub fn check_type(&self) -> Result<(), Problem> {
        self.kind.as_deref().map_or(Ok(()), check_type)
    }

    /// Whether the change sets a price on the item or on one of its units, so
    /// the tenant's base currency is needed. Clearing a price does not.
    #[must_use]
    pub fn sends_price(&self) -> bool {
        matches!(self.sales_price, Nullable::Value(_))
            || matches!(self.purchase_price, Nullable::Value(_))
            || self.units.iter().flatten().any(ItemUnitRequest::has_price)
    }

    /// Trims the checked body into what the model takes.
    #[must_use]
    pub fn into_domain(self) -> ItemChanges {
        ItemChanges {
            sku: self.sku.map(|sku| sku.trim().to_string()),
            name: self.name.map(|name| name.trim().to_string()),
            description: convert(self.description, |text| non_blank(Some(text))),
            item_type: self.kind.as_deref().and_then(ItemType::parse),
            unit: self.unit.map(|unit| unit.trim().to_string()),
            units: self.units.map(units_into_domain),
            is_stocked: self.is_stocked,
            default_warehouse_id: convert(self.default_warehouse_id, |id| parse_warehouse_id(&id)),
            sales_price: convert(self.sales_price, MoneyRequest::into_domain),
            purchase_price: convert(self.purchase_price, MoneyRequest::into_domain),
            sales_account_id: convert(self.sales_account_id, |id| parse_account_id(&id)),
            purchase_account_id: convert(self.purchase_account_id, |id| parse_account_id(&id)),
            tax_rate_id: self.tax_rate_id,
        }
    }
}
