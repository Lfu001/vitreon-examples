use std::{error::Error, num::NonZeroUsize};

use futures::executor::block_on;
use vitreon::{
    Admin, BackupOptions, Batch, Commands, Database, ParamLayout, Pipeline, PipelineDescriptor,
    RequestStatus, Schema, StreamOptions, Table, Target,
};

#[derive(Table)]
struct Item {
    #[vitreon(primary_key)]
    id: i64,
}

#[derive(Schema)]
#[allow(dead_code)]
struct Shop {
    items: Item,
}

fn main() -> Result<(), Box<dyn Error>> {
    block_on(async {
        let directory = tempfile::tempdir()?;
        let root = directory.path().canonicalize()?;
        let source = Target::path(root.join("source"));
        let archive = root.join("shop.backup");
        let destination = Target::path(root.join("restored"));

        let db = Database::<Shop>::create(&source).await?;
        let insert = db
            .prepare(&Pipeline::new(PipelineDescriptor {
                operation: Item::insert().batch(),
                params: Batch::<Item>::layout(),
            }))
            .await?;
        let items = Batch::try_from_iter((1..=3).map(|id| Item { id }), 3)?;
        let committed = db
            .transaction(async |tx| {
                let tickets = tx.submit(Commands::write(insert.bind(items)?)).await?;
                Ok::<_, Box<dyn Error>>(tickets.writes.return_with_value(tx.request_id()))
            })
            .await?;
        assert_eq!(committed.outputs, 3);
        let request = committed.value;
        drop(db);

        let db = Database::<Shop>::open_read_only(&source).await?;
        assert_eq!(db.request_status(request).await?, RequestStatus::Committed);
        let limits = BackupOptions::new(1024 * 1024);
        let saved = db.backup(&archive, limits).await?;
        let restored = Admin::restore(&archive, &destination, limits).await?;
        assert_eq!(restored, saved);

        let copy = Database::<Shop>::open_read_only(&destination).await?;
        let list = copy
            .prepare(&Pipeline::new(PipelineDescriptor {
                operation: Item::select(Item::id).order_by(Item::id.asc()),
                params: ParamLayout::<()>::new(),
            }))
            .await?;
        let options = StreamOptions::new(NonZeroUsize::new(2).unwrap(), 3);
        copy.transaction(async |tx| {
            let tickets = tx
                .submit(Commands::read_batched(list.bind(())?, options))
                .await?;
            {
                let mut rows = tx.readback_batched(tickets.reads).await?;
                assert_eq!(rows.try_next_batch().await?, Some(vec![1, 2]));
                assert_eq!(rows.try_next_batch().await?, Some(vec![3]));
                assert_eq!(rows.try_next_batch().await?, None);
            }
            Ok::<_, Box<dyn Error>>(tx.complete(()))
        })
        .await?;
        println!("Verified the source commit and all 3 restored rows.");
        Ok(())
    })
}
