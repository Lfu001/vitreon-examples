use std::error::Error;

use futures::executor::block_on;
use vitreon::{
    Commands, Database, ParamLayout, Params, Pipeline, PipelineDescriptor, Schema, Table, Target,
};

#[derive(Table, Params)]
struct Stock {
    #[vitreon(primary_key)]
    sku: i64,
    available: i64,
}

#[derive(Schema)]
#[allow(dead_code)]
struct Shop {
    stock: Stock,
}

#[derive(Params)]
struct Order {
    sku: i64,
    quantity: i64,
}

fn main() -> Result<(), Box<dyn Error>> {
    block_on(async {
        let db = Database::<Shop>::create(&Target::temporary()).await?;
        let insert = db
            .prepare(&Pipeline::new(PipelineDescriptor {
                operation: Stock::insert().values(Stock::layout().slots()),
                params: Stock::layout(),
            }))
            .await?;
        let inserted = db
            .transaction(async |tx| {
                let item = insert.bind(Stock {
                    sku: 42,
                    available: 3,
                })?;
                let tickets = tx.submit(Commands::write(item)).await?;
                Ok::<_, Box<dyn Error>>(tickets.writes.finish())
            })
            .await?;
        assert_eq!(inserted.outputs, 1);

        // Check the available units and subtract the requested amount in one update.
        let order = Order::layout().slots();
        let reserve = db
            .prepare(&Pipeline::new(PipelineDescriptor {
                operation: Stock::update()
                    .filter(
                        Stock::sku
                            .eq(order.sku)
                            .and(Stock::available.ge(order.quantity)),
                    )
                    .set(Stock::available, Stock::available - order.quantity),
                params: Order::layout(),
            }))
            .await?;
        let lookup = db
            .prepare(&Pipeline::new(PipelineDescriptor {
                operation: Stock::select(Stock::available).filter(Stock::sku.eq(42_i64)),
                params: ParamLayout::<()>::new(),
            }))
            .await?;

        for quantity in [2, 2] {
            assert!(quantity > 0);
            let committed = db
                .transaction(async |tx| {
                    let order = reserve.bind(Order { sku: 42, quantity })?;
                    let tickets = tx.submit(Commands::write(order)).await?;
                    Ok::<_, Box<dyn Error>>(tickets.writes.finish())
                })
                .await?;
            let updated = committed.outputs;
            println!("Requested {quantity} units. Rows updated: {updated}.");
        }

        let remaining = db
            .transaction(async |tx| {
                let tickets = tx.submit(Commands::read(lookup.bind(())?)).await?;
                let value = {
                    let mut rows = tx.readback(tickets.reads).await?;
                    let value = rows.try_next().await?.expect("the original SKU");
                    assert_eq!(rows.try_next().await?, None);
                    value
                };
                Ok::<_, Box<dyn Error>>(tx.complete(value))
            })
            .await?
            .value;
        println!("SKU 42 remaining: {remaining}");
        Ok(())
    })
}
