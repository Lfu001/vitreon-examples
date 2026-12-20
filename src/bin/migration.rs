use std::{error::Error, sync::OnceLock};

use futures::executor::block_on;
use vitreon::{
    Commands, Database, Migration, ParamLayout, Params, Pipeline, PipelineDescriptor, Schema,
    SchemaHistory, Table, Target, Uuid,
};

#[derive(Table, Params)]
struct StockV1 {
    #[vitreon(primary_key)]
    sku: i64,
    available: i64,
}

#[derive(Schema)]
#[vitreon(history = history_v1)]
#[allow(dead_code)]
struct ShopV1 {
    stock: StockV1,
}

fn history_v1() -> &'static SchemaHistory {
    // Choose a stable, unique lineage for your own schema.
    const LINEAGE: Uuid = Uuid::from_bytes([
        0x3a, 0x56, 0x29, 0x60, 0xe4, 0xc5, 0x4e, 0x8b, 0x81, 0xd5, 0x7b, 0x4c, 0xaf, 0x11, 0x91,
        0x03,
    ]);
    static HISTORY: OnceLock<SchemaHistory> = OnceLock::new();
    HISTORY.get_or_init(|| {
        SchemaHistory::initial::<ShopV1>(LINEAGE, 1).expect("valid initial history")
    })
}

#[derive(Table)]
struct StockV2 {
    #[vitreon(primary_key)]
    sku: i64,
    on_hand: i64,
}

#[derive(Schema)]
#[vitreon(history = history_v2)]
#[allow(dead_code)]
struct ShopV2 {
    stock: StockV2,
}

fn history_v2() -> &'static SchemaHistory {
    static HISTORY: OnceLock<SchemaHistory> = OnceLock::new();
    HISTORY.get_or_init(|| {
        Migration::after(history_v1().clone(), 2)
            .rename_column(StockV1::available, "on_hand")
            .finish::<ShopV2>()
            .expect("the rename matches ShopV2")
    })
}

fn main() -> Result<(), Box<dyn Error>> {
    block_on(async {
        let directory = tempfile::tempdir()?;
        let target = Target::path(directory.path().canonicalize()?.join("shop"));
        let db = Database::<ShopV1>::create(&target).await?;
        let insert = db
            .prepare(&Pipeline::new(PipelineDescriptor {
                operation: StockV1::insert().values(StockV1::layout().slots()),
                params: StockV1::layout(),
            }))
            .await?;
        let inserted = db
            .transaction(async |tx| {
                let item = insert.bind(StockV1 {
                    sku: 42,
                    available: 3,
                })?;
                let tickets = tx.submit(Commands::write(item)).await?;
                Ok::<_, Box<dyn Error>>(tickets.writes.finish())
            })
            .await?;
        assert_eq!(inserted.outputs, 1);
        drop(insert);
        drop(db);

        // Apply the explicit history step before opening with the new schema.
        let migrated = Database::<ShopV2>::migrate_from::<ShopV1>(&target).await?;
        drop(migrated);
        let db = Database::<ShopV2>::open_read_only(&target).await?;
        let lookup = db
            .prepare(&Pipeline::new(PipelineDescriptor {
                operation: StockV2::select(StockV2::on_hand).filter(StockV2::sku.eq(42_i64)),
                params: ParamLayout::<()>::new(),
            }))
            .await?;
        let on_hand = db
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
        println!("Migrated SKU 42. Units on hand: {on_hand}.");
        Ok(())
    })
}
