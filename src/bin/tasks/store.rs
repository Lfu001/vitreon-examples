//! Keep Vitreon operations separate from presentation and input handling.

use std::error::Error;
use vitreon::table::TableOperations;
use vitreon::{
    Database, OpenError, ParamLayout, Params, Pipeline, PipelineDescriptor, Schema, Table, Target,
    WriteOperation,
};

type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

#[derive(Table, Params, Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    #[vitreon(primary_key)]
    pub id: i64,
    pub title: String,
    pub done: bool,
}

#[derive(Schema)]
#[allow(dead_code)]
struct List {
    tasks: Entry,
}

#[derive(Clone)]
pub struct Store(Database<List>);

pub enum Change {
    Add(Entry),
    Rename(i64, String),
    Toggle(i64, bool),
    Delete(i64),
}

impl Store {
    pub async fn open(target: &Target) -> Result<Self> {
        let db = match Database::open(target).await {
            Ok(db) => db,
            Err(OpenError::NotFound) => Database::create(target).await?,
            Err(error) => return Err(error.into()),
        };
        Ok(Self(db))
    }

    pub async fn apply(&self, change: Change) -> Result<Vec<Entry>> {
        match change {
            Change::Add(entry) => {
                self.write(Entry::insert().values(Entry::layout().slots()), entry)
                    .await?
            }
            Change::Rename(id, title) => {
                self.write(
                    Entry::update()
                        .filter(Entry::id.eq(id))
                        .set(Entry::title, title),
                    (),
                )
                .await?
            }
            Change::Toggle(id, done) => {
                self.write(
                    Entry::update()
                        .filter(Entry::id.eq(id))
                        .set(Entry::done, done),
                    (),
                )
                .await?
            }
            Change::Delete(id) => {
                self.write(Entry::delete().filter(Entry::id.eq(id)), ())
                    .await?
            }
        }
        self.load().await
    }

    async fn write<P: Params, O: WriteOperation<Output = u64>>(
        &self,
        operation: O,
        params: P,
    ) -> Result<()> {
        let prepared = self
            .0
            .prepare(&Pipeline::new(PipelineDescriptor {
                operation,
                params: ParamLayout::new(),
            }))
            .await?;
        let mut tx = self.0.begin().await?;
        let mut commands = tx.encoder();
        let ticket = commands.write(prepared.bind(params)?)?;
        tx.submit(commands.finish()).await?;
        if tx.commit().await?.output(ticket)? != 1 {
            return Err("The task no longer exists.".into());
        }
        Ok(())
    }

    pub async fn load(&self) -> Result<Vec<Entry>> {
        let list = self
            .0
            .prepare(&Pipeline::new(PipelineDescriptor {
                operation: Entry::select((Entry::id, Entry::title, Entry::done))
                    .order_by(Entry::id.desc()),
                params: ParamLayout::<()>::new(),
            }))
            .await?;
        let mut tx = self.0.begin().await?;
        let mut commands = tx.encoder();
        let read = commands.read(list.bind(())?)?;
        tx.submit(commands.finish()).await?;
        let mut rows = tx.readback(read).await?;
        let mut entries = Vec::new();
        while let Some((id, title, done)) = rows.try_next().await? {
            entries.push(Entry { id, title, done });
        }
        drop(rows);
        tx.commit().await?;
        Ok(entries)
    }
}
