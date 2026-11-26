use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_inventory::{
    app::App,
    models::items::{self, ItemType, NewItem, NewUnit, Price},
};
use zerpto_proto::inventory::v1::{ItemStatus, ItemType as WireType};

use super::ask::ask;

#[tokio::test]
#[serial]
async fn an_item_is_described_and_stays_when_archived() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let (tenant, account) = (Uuid::now_v7(), Uuid::now_v7());
    let price = |amount: i64| Price {
        amount: amount.into(),
        currency: "IDR".to_string(),
    };
    let item = items::Model::create_in_tenant(
        db,
        tenant,
        NewItem {
            sku: "S-1".to_string(),
            name: "Kopi".to_string(),
            description: None,
            item_type: ItemType::Goods,
            unit: "kg".to_string(),
            units: vec![NewUnit {
                unit: "box".to_string(),
                factor: 12.into(),
                sales_price: Some(price(1000)),
                purchase_price: None,
            }],
            is_stocked: true,
            default_warehouse_id: None,
            sales_price: Some(price(90)),
            purchase_price: None,
            sales_account_id: Some(account),
            purchase_account_id: None,
            tax_rate_id: None,
        },
        Some("IDR"),
    )
    .await
    .unwrap()
    .unwrap();
    let id = item.id.to_string();

    let response = ask(db, &tenant.to_string(), std::slice::from_ref(&id))
        .await
        .expect("a normal answer")
        .into_inner();
    let [found] = response.items.as_slice() else {
        panic!("one item: {response:?}");
    };
    assert_eq!(found.item_id, id);
    assert_eq!(found.status(), ItemStatus::Active);
    assert_eq!(found.item_type(), WireType::Goods);
    assert_eq!(found.sales_account_id, Some(account.to_string()));
    assert_eq!(found.purchase_account_id, None);
    assert!(found.is_stocked);
    assert_eq!(found.sku, "S-1");
    assert_eq!(found.unit.as_deref(), Some("kg"));
    let sales = found.sales_price.as_ref().expect("a sales price");
    assert_eq!(
        (sales.amount.as_str(), sales.currency.as_str()),
        ("90.00", "IDR")
    );
    assert!(found.purchase_price.is_none());
    assert_eq!(found.units[0].factor, "12.00");
    assert!(found.units[0].purchase_price.is_none());
    assert_eq!(found.tax_rate_id, None);
    assert!(found.created_at.is_some() && found.updated_at.is_some());

    item.archive(db).await.unwrap();
    let response = ask(db, &tenant.to_string(), &[id])
        .await
        .expect("a normal answer")
        .into_inner();
    assert_eq!(response.items[0].status(), ItemStatus::Archived);
}
