//! The keyed read's three indexes over the engine's own schema, against Postgres: each is applied as a migration after the engine's
//! last step, the way the schema will carry them (a new step goes at the end, so they are numbered after the engine's last step
//! as `Step` states it). That the expression of the whole key is valid in the database (a bytea read as a bigint) and that the indexes build over
//! the tables the engine makes are shown by the migrator accepting them; applying the migrator again changes nothing.

use engine::schema::Step;
use sea_query::PostgresQueryBuilder;
use sqlx::migrate::{Migration, MigrationType, Migrator};
use sqlx::postgres::PgPoolOptions;
use std::borrow::Cow;
use store::keyed::key::Key;
use support::database::Database;

fn shown<T: std::fmt::Debug>(failure: T) -> String {
    format!("{failure:?}")
}

fn migrator() -> Result<Migrator, String> {
    let mut every: Vec<Migration> = Step::migrations();
    let last = every.iter().map(|m| m.version).max().ok_or("the engine states no schema step")?;
    for (after, description, index) in [(1, "fact ordered lookup", Key::ordered_lookup()), (2, "fact equal lookup", Key::equal_lookup()), (3, "unit kind lookup", Key::kind_lookup())] {
        let number = last.checked_add(after).ok_or("an index's number overflows after the last step")?;
        every.push(Migration::new(number, Cow::Borrowed(description), MigrationType::Simple, Cow::Owned(index.build(PostgresQueryBuilder)), false));
    }
    Ok(Migrator { migrations: Cow::Owned(every), ignore_missing: false, locking: true, no_tx: false })
}

#[test]
fn compatible_the_keyed_indexes_build_over_the_engines_schema_and_apply_once() -> Result<(), String> {
    let database = Database::create("keyed_indexes")?;
    support::project::run(async {
        let pool = PgPoolOptions::new().max_connections(2).connect(database.url()).await.map_err(shown)?;
        migrator()?.run(&pool).await.map_err(shown)?;
        migrator()?.run(&pool).await.map_err(shown)?;
        pool.close().await;
        Ok(())
    })
}
