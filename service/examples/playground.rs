#[allow(unused_imports)]
use loco_rs::{cli::playground, prelude::*};
use zerpto_inventory::app::App;

#[tokio::main]
async fn main() -> loco_rs::Result<()> {
    let _ctx = playground::<App>().await?;

    // let active_model: warehouses::ActiveModel = warehouses::ActiveModel {
    //     code: Set("WH-JKT-01".to_string()),
    //     name: Set("Gudang Jakarta Pusat".to_string()),
    //     ..Default::default()
    // };
    // active_model.insert(&ctx.db).await.unwrap();

    // let res = warehouses::Entity::find().all(&ctx.db).await.unwrap();
    // println!("{:?}", res);
    println!("welcome to playground. edit me at `examples/playground.rs`");

    Ok(())
}
