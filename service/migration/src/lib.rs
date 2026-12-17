#![allow(elided_lifetimes_in_paths)]
#![allow(clippy::wildcard_imports)]
pub use sea_orm_migration::prelude::*;

mod m20261130_000001_warehouses;
mod m20261201_000001_items;
mod m20261208_000001_item_average_cost;
mod m20261208_000002_stock_levels;
mod m20261208_000003_stock_movements;
mod m20261208_000004_stock_postings;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            // Core migrations first (the transactional outbox).
            Box::new(zerpto_core::events::outbox::Migration),
            Box::new(m20261130_000001_warehouses::Migration),
            Box::new(m20261201_000001_items::Migration),
            Box::new(m20261208_000001_item_average_cost::Migration),
            Box::new(m20261208_000002_stock_levels::Migration),
            Box::new(m20261208_000003_stock_movements::Migration),
            Box::new(m20261208_000004_stock_postings::Migration),
            // inject-above (do not remove this comment)
        ]
    }
}
