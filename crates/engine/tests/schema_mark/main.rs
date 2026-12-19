//! A step's verdict is its own column on the recorded migration row: `Compat::admit` reads the column, never the description,
//! so no description's wording can change a verdict. Every step of the record, the keys and the secrets records the verdict its
//! own field states, and a description that begins with the breaking word leaves a compatible verdict compatible (defects.md
//! row 60).

use engine::refusal::Refusal;
use engine::{migrate::Compat, schema::Step};
use engine::walls::Walls;
use fixture::{run, shown, unsigned};
use sea_query::{Alias, ColumnDef, PostgresQueryBuilder, Table};
use sqlx::migrate::{Migration, Migrator};
use sqlx::postgres::PgPool;
use std::borrow::Cow;
use support::database::Database;

/// The migrator of `migrations`, as a build runs them.
fn migrator(migrations: Vec<Migration>) -> Migrator {
    Migrator { migrations: Cow::Owned(migrations), ignore_missing: true, locking: true, no_tx: false }
}

/// An engine over the database at `url`, as a build starting on it.
async fn engine_at(url: &str) -> Result<Walls, String> {
    Walls::connect(url, 2, engine::keys::empty(), unsigned()).await.map_err(shown)
}

/// Every recorded step and the verdict its row carries, read through the schema's own typed reader.
async fn recorded(url: &str) -> Result<Vec<(i64, Option<String>)>, String> {
    use sqlx::Connection;
    let mut connection = sqlx::postgres::PgConnection::connect(url).await.map_err(shown)?;
    Compat::recorded(&mut connection).await.map_err(shown)
}

/// The verdict the recorded row of `version` carries, or absent when no row does.
fn verdict(recorded: &[(i64, Option<String>)], version: i64) -> Option<String> {
    recorded.iter().find(|(recorded, _verdict)| *recorded == version).and_then(|(_recorded, verdict)| verdict.clone())
}

/// A step after this build's last that makes a table, carrying `verdict` in its recorded row.
fn added(number: i64, description: &str, verdict: Compat) -> Migration {
    let mut create = Table::create();
    let _table = create.table(Alias::new("compat_marked")).col(ColumnDef::new(Alias::new("id")).big_integer());
    verdict.recorded_from(number, description, create.build(PostgresQueryBuilder), Step::VerdictColumn.number())
}

#[test]
fn every_steps_recorded_verdict_is_its_verdict() -> Result<(), String> {
    let database = Database::create("schema_mark_steps")?;
    run(async {
        let pool = PgPool::connect(database.url()).await.map_err(shown)?;
        migrator(Step::migrations()).run(&pool).await.map_err(shown)?;
        let recorded = recorded(database.url()).await?;
        for step in Step::each() {
            let read = verdict(&recorded, step.number());
            if read.as_deref() != Some(step.compat().word()) {
                return Err(format!("step {} records {read:?}, not its verdict {:?}", step.number(), step.compat().word()));
            }
        }
        Ok(())
    })
}

#[test]
fn every_keys_and_seeds_recorded_verdict_is_compatible() -> Result<(), String> {
    for (name, migrations) in [
        ("schema_mark_keys", engine::keys::KeyStore::migrations()),
        ("schema_mark_seeds", engine::seeds::migrations()),
    ] {
        let database = Database::create(name)?;
        run(async {
            let pool = PgPool::connect(database.url()).await.map_err(shown)?;
            migrator(migrations).run(&pool).await.map_err(shown)?;
            for (version, read) in recorded(database.url()).await? {
                if read.as_deref() != Some(Compat::Compatible.word()) {
                    return Err(format!("a {name} step {version} records {read:?}, not {:?}", Compat::Compatible.word()));
                }
            }
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn a_description_beginning_with_the_breaking_word_does_not_change_a_compatible_verdict() -> Result<(), String> {
    let database = Database::create("schema_mark_description")?;
    run(async {
        let url = database.url();
        let later = Step::FoundedWalls.number().saturating_add(1);
        let extra = added(later, "breaking: a step that only adds a table", Compat::Compatible);
        let moving = migrator(Step::migrations().into_iter().chain([extra]).collect());
        engine_at(url).await?.apply(&moving).await.map_err(|refusal| format!("applying the marked compatible step: {refusal:?}"))?;
        let read = verdict(&recorded(url).await?, later);
        if read.as_deref() != Some(Compat::Compatible.word()) {
            return Err(format!("a compatible step whose description begins with the breaking word records {read:?}"));
        }
        // The build that does not hold the step reads its column, never its description, and runs beside it.
        engine_at(url).await?.migrate().await.map_err(|refusal| format!("a build beside the marked compatible step: {refusal:?}"))?;
        Ok(())
    })
}

#[test]
fn a_recorded_verdict_round_trips_through_its_column() -> Result<(), String> {
    let database = Database::create("schema_mark_round_trip")?;
    run(async {
        let url = database.url();
        let later = Step::FoundedWalls.number().saturating_add(1);
        let extra = added(later, "a step that removes a table", Compat::Breaking);
        let moving = migrator(Step::migrations().into_iter().chain([extra]).collect());
        engine_at(url).await?.apply(&moving).await.map_err(shown)?;
        let read = verdict(&recorded(url).await?, later);
        if read.as_deref() != Some(Compat::Breaking.word()) {
            return Err(format!("a breaking step's recorded row records {read:?}"));
        }
        match engine_at(url).await?.migrate().await {
            Err(Refusal::MigrationBreaking(_step)) => Ok(()),
            other => Err(format!("a build beside the breaking step: want MigrationBreaking, got {other:?}")),
        }
    })
}
