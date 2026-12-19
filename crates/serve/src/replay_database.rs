//! The act on a replay's database, carried out on its server.

use crate::replica::Replica;
use contract::refusal::Refusal;
use sqlx::migrate::MigrateDatabase;
use sqlx::postgres::Postgres;

impl Replica {
    /// The replay database at `url` made or taken away, on a task of its own: sqlx's futures borrow the URL in a way a
    /// connection's task cannot hold.
    pub(crate) async fn at(self, url: String) -> Result<(), Refusal> {
        let task = tokio::spawn(async move {
            match self {
                Self::Made => Postgres::create_database(&url).await,
                Self::Gone => Postgres::force_drop_database(&url).await,
            }
        });
        match task.await {
            Ok(Ok(())) => Ok(()),
            Ok(Err(database)) => Err(Refusal::ReplayDatabase(database)),
            Err(_task) => Err(Refusal::ReplayUnmade),
        }
    }
}
