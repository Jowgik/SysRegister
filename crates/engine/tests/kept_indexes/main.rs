//! The indexes of the kept tables (founder, 2026-12-28: "indexing is important, so build it now for all db."): each index a kind
//! declares holds its columns and then the order of the records, is not unique, and is made only when it is not there; a table made
//! before its index was declared gains it on the next open with its records as they were; and processes that open one database at once
//! all open it. That every read by value names a declared index is held by the types (tests/compile-proof/programs/engine/
//! a-kept-read-takes-no-bare-columns.rs, a-kept-read-names-a-declared-index.rs beside it). The checks on a database run on a real Postgres (`DATABASE_URL`, a database of its own) and return `Result<(), Failure>` (no assert macro,
//! clippy.toml).

use base::id::{self, Uuid};
use engine::migrate::{Compat, migrator_of};
use engine::seeds::StopRow;
use engine::seeds::backup::{self, BackupEvent, BackupRow};
use engine::seeds::backup_key::BackupKeyRow;
use engine::seeds::stands::StandsRow;
use engine::seeds::webhook_waiting::TaggedRow;
use fixture::{outside_count, run};
use sea_query::{Alias, PostgresQueryBuilder};
use sqlx::migrate::Migration;
use store::kept::{self, Kept};
use support::database::Database;
use support::failure::{Failure, same};

/// The database's own list of its indexes.
const INDEXES: &str = "pg_indexes";

/// How many processes open one database at once.
const OPENERS: usize = 6;

/// The statements that make the indexes of `K`.
fn made<K: Kept>() -> Vec<String> {
    kept::indexes::<K>().iter().map(|index| index.build(PostgresQueryBuilder)).collect()
}

/// The database at `url` as an earlier build left it: the backups table with no index but its primary key, holding `rows`.
async fn earlier(url: &str, rows: &[BackupRow]) -> Result<(), Failure> {
    let mut steps: Vec<Migration> = vec![Compat::Compatible.migration(1, "the table", kept::create::<BackupRow>().build(PostgresQueryBuilder))];
    for (number, row) in (2_i64..).zip(rows) {
        steps.push(Compat::Compatible.migration(number, "a record", kept::insert(row)?.to_string(PostgresQueryBuilder)));
    }
    let pool = engine::kept::connect(url, 1).await?;
    migrator_of(steps).set_ignore_missing(false).run(&pool).await?;
    pool.close().await;
    Ok(())
}

fn began(product: Uuid, at: i64) -> BackupRow {
    BackupRow::new(product, at, BackupEvent::LogBegan { lineage: id::issue() })
}

#[test]
fn ssot_each_declared_index_holds_its_columns_and_then_the_order() -> Result<(), Failure> {
    same("the indexes of the backups", &made::<BackupRow>(), &vec![String::from(r#"CREATE INDEX IF NOT EXISTS "product_backups_by_product" ON "product_backups" ("product", "kept_order")"#)])?;
    same("the indexes of the backup keys", &made::<BackupKeyRow>(), &vec![String::from(r#"CREATE INDEX IF NOT EXISTS "backup_keys_by_product" ON "backup_keys" ("product", "kept_order")"#)])?;
    same("the indexes of the stands", &made::<StandsRow>(), &vec![String::from(r#"CREATE INDEX IF NOT EXISTS "product_stands_by_product" ON "product_stands" ("product", "kept_order")"#)])?;
    same(
        "the indexes of the waiting webhooks",
        &made::<TaggedRow>(),
        &vec![
            String::from(r#"CREATE INDEX IF NOT EXISTS "webhook_waiting_by_wall_first_attempt" ON "webhook_waiting" ("wall", "first_attempt", "kept_order")"#),
            String::from(r#"CREATE INDEX IF NOT EXISTS "webhook_waiting_by_first_attempt_wall" ON "webhook_waiting" ("first_attempt", "wall", "kept_order")"#),
        ],
    )?;
    same("the indexes of the stop states, which are read whole", &made::<StopRow>(), &Vec::new())
}

#[test]
fn compatible_an_earlier_table_gains_its_index_and_keeps_its_records() -> Result<(), Failure> {
    let database = Database::create("kept_earlier")?;
    run(async {
        let url = database.url();
        let (product, other) = (id::issue(), id::issue());
        let rows = [began(product, 1), began(other, 2), began(product, 3)];
        earlier(url, &rows).await?;
        let before = outside_count(url, Alias::new(INDEXES)).await?;
        let pool = engine::kept::connect(url, 2).await?;
        let table = backup::table(&pool).await?;
        let gained = before.checked_add(1).ok_or_else(|| Failure::overflow("a count of indexes"))?;
        same("the indexes once the table is opened", &outside_count(url, Alias::new(INDEXES)).await?, &gained)?;
        let again = backup::table(&pool).await?;
        same("the indexes once it is opened again", &outside_count(url, Alias::new(INDEXES)).await?, &gained)?;
        let [first, _of_other, last] = rows;
        let later = began(product, 4);
        again.append(&later).await?;
        same("the product's records, in the order appended", &backup::of(&table, product).await?, &vec![first, last, later])
    })
}

#[test]
fn concurrent_openers_of_one_database_all_open_it() -> Result<(), Failure> {
    let database = Database::create("kept_openers")?;
    run(async {
        let product = id::issue();
        let row = began(product, 1);
        earlier(database.url(), std::slice::from_ref(&row)).await?;
        let mut openers = Vec::with_capacity(OPENERS);
        for _opener in 0..OPENERS {
            let url = database.url().to_owned();
            openers.push(tokio::spawn(async move {
                let pool = engine::kept::connect(&url, 1).await?;
                backup::of(&backup::table(&pool).await?, product).await
            }));
        }
        for opener in openers {
            same("the records an opener reads", &opener.await??, &vec![row.clone()])?;
        }
        Ok(())
    })
}
