use std::error::Error;

use futures::executor::block_on;
use vitreon::{
    Database, ParamLayout, Params, Pipeline, PipelineDescriptor, Schema, Table, Target, commands,
};

#[derive(Table, Params)]
struct Stock {
    #[vitreon(primary_key)]
    sku: i64,
    available: i64,
}

#[derive(Schema)]
#[allow(dead_code)] // The schema declares the table. We only construct Stock values.
struct Shop {
    stock: Stock,
}

fn main() -> Result<(), Box<dyn Error>> {
    block_on(async {
        let target = Target::temporary();
        let db = Database::<Shop>::create(&target).await?;

        let params = Stock::layout();
        let insert = Pipeline::new(PipelineDescriptor {
            operation: Stock::insert().values(params.slots()),
            params,
        });
        let lookup = Pipeline::new(PipelineDescriptor {
            operation: Stock::select(Stock::available).filter(Stock::sku.eq(42_i64)),
            params: ParamLayout::<()>::new(),
        });
        let add = db.prepare(&insert).await?;
        let find = db.prepare(&lookup).await?;

        let committed = db
            .transaction(async |tx| {
                let commands = commands! {
                    insert: write(add.bind(Stock { sku: 42, available: 3 })?),
                    stock: read(find.bind(())?),
                };
                let tickets = tx.submit(commands).await?;
                let available = {
                    let mut rows = tx.readback(tickets.reads.stock).await?;
                    let available = rows.try_next().await?.expect("the inserted row");
                    assert_eq!(rows.try_next().await?, None);
                    available
                };
                Ok::<_, Box<dyn Error>>(tickets.writes.return_with_value(available))
            })
            .await?;
        let inserted = committed.outputs.into_named().insert;
        let available = committed.value;
        assert_eq!((inserted, available), (1, 3));
        println!("Inserted {inserted} row. SKU 42 has {available} units.");
        Ok(())
    })
}
