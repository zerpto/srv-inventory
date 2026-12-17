use chrono::NaiveDate;
use tonic::Status;
use uuid::Uuid;
use zerpto_proto::inventory::v1::{PostStockMovementsRequest, StockMovementLine, StockSourceType};

use super::{parse_decimal::parse_decimal, parse_id::parse_id};
use crate::models::stock_postings::{NewPosting, PostingLine, PostingSource};

/// The most lines one posting may hold.
const MAX_LINES: usize = 500;

fn invalid(message: &str) -> Status {
    Status::invalid_argument(message)
}

/// A plain UUID the field rules require; a prefixed API id is refused too.
fn required_id(value: &str, field: &str) -> Result<Uuid, Status> {
    parse_id(value).ok_or_else(|| invalid(&format!("{field} must be a plain UUID")))
}

fn read_line(
    source: PostingSource,
    index: usize,
    line: &StockMovementLine,
) -> Result<PostingLine, Status> {
    let field = |name: &str| format!("lines[{index}].{name}");
    let item_id = required_id(&line.item_id, &field("item_id"))?;
    let quantity = parse_decimal(&line.quantity, 2, true)
        .filter(|quantity| !quantity.is_zero())
        .ok_or_else(|| {
            invalid(&format!(
                "{} must be a non-zero decimal with at most two decimals",
                field("quantity")
            ))
        })?;
    if quantity.is_sign_positive() != source.adds_stock() {
        return Err(invalid(&format!(
            "{} must be positive on a goods receipt and negative on a delivery",
            field("quantity")
        )));
    }
    let unit_cost = match (&line.unit_cost, source) {
        (None, _) => None,
        (Some(_), PostingSource::Delivery) => {
            return Err(invalid(&format!(
                "{} must be absent on a delivery",
                field("unit_cost")
            )))
        }
        (Some(cost), PostingSource::GoodsReceipt) => {
            Some(parse_decimal(cost, 4, false).ok_or_else(|| {
                invalid(&format!(
                    "{} must be a decimal of at least zero with at most four decimals",
                    field("unit_cost")
                ))
            })?)
        }
    };
    Ok(PostingLine {
        item_id,
        quantity,
        unit_cost,
    })
}

/// Checks a request against the rules written on its fields and reads it.
/// Returns the tenant with the posting.
///
/// # Errors
///
/// `INVALID_ARGUMENT` naming the first field that breaks a rule: a caller
/// bug.
pub fn read_posting(request: &PostStockMovementsRequest) -> Result<(Uuid, NewPosting), Status> {
    let tenant_id = required_id(&request.tenant_id, "tenant_id")?;
    let source = match StockSourceType::try_from(request.source_type) {
        Ok(StockSourceType::GoodsReceipt) => PostingSource::GoodsReceipt,
        Ok(StockSourceType::Delivery) => PostingSource::Delivery,
        _ => return Err(invalid("source_type must be a goods receipt or a delivery")),
    };
    let source_id = required_id(&request.source_id, "source_id")?;
    let date = (request.date.len() == 10)
        .then(|| NaiveDate::parse_from_str(&request.date, "%Y-%m-%d").ok())
        .flatten()
        .ok_or_else(|| invalid("date must be YYYY-MM-DD"))?;
    let warehouse_id = required_id(&request.warehouse_id, "warehouse_id")?;
    if request.lines.len() > MAX_LINES {
        return Err(invalid("lines must hold at most 500 movements"));
    }
    let lines = request
        .lines
        .iter()
        .enumerate()
        .map(|(index, line)| read_line(source, index, line))
        .collect::<Result<Vec<_>, _>>()?;
    Ok((
        tenant_id,
        NewPosting {
            source,
            source_id,
            date,
            warehouse_id,
            lines,
        },
    ))
}
