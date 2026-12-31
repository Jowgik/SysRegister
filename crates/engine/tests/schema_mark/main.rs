//! A step's verdict is its own column on the recorded migration row: `Compat::admit` reads the column, never the description,
//! so no description's wording can change a verdict. Every step of the record, the keys and the secrets records the verdict its
//! own field states, and a description that begins with the breaking word leaves a compatible verdict compatible (defects.md
//! row 60).

use engine::refusal::Refusal;
use engine::{migrate::{Compat, migrator_of}, schema::Step};
use engine::walls::Walls;
use fixture::{run, unsigned};
use sea_query::{Alias, ColumnDef, PostgresQueryBuilder, Table};
use sqlx::migrate::{Migration, Migrator};
use sqlx::postgres::PgPool;
use support::database::Database;
use support::failure::Failure;

/// The migrator of `migrations`, as a build runs them.
fn migrator(migrations: Vec<Migration>) -> Migrator {
    migrator_of(migrations)
}

/// An engine over the database at `url`, as a build starting on it.
async fn engine_at(url: &str) -> Result<Walls, Failure> {
    Ok(Walls::connect(url, 2, engine::keys::empty(), unsigned()).await?)
}

/// Every recorded step and the verdict its row carries, read through the schema's own typed reader.
async fn recorded(url: &str) -> Result<Vec<(i64, Option<String>)>, Failure> {
    use sqlx::Connection;
    let mut connection = sqlx::postgres::PgConnection::connect(url).await?;
    Ok(Compat::recorded(&mut connection).await?)
}

/// The verdict the recorded row of `version` carries, or absent when no row does.
fn verdict(recorded: &[(i64, Option<String>)], version: i64) -> Option<String> {
    recorded.iter().find(|(recorded, _verdict)| *recorded == version).and_then(|(_recorded, verdict)| verdict.clone())
}

/// The number of the step after this build's last, as `Step::migrations()` gives the last (as `crates/store/tests/keyed_indexes.rs`
/// numbers its steps), so a step this build adds never collides with the simulated one.
fn past_last() -> Result<i64, Failure> {
    let last = Step::migrations().iter().map(|migration| migration.version).max().ok_or_else(|| Failure::missing("a schema step", "the steps this build states"))?;
    last.checked_add(1).ok_or_else(|| Failure::overflow("a later build's step number, one past the last step"))
}

/// A step after this build's last that makes a table, carrying `verdict` in its recorded row.
fn added(number: i64, description: &str, verdict: &Compat) -> Migration {
    let mut create = Table::create();
    let _table = create.table(Alias::new("compat_marked")).col(ColumnDef::new(Alias::new("id")).big_integer());
    verdict.recorded_from(number, description, create.build(PostgresQueryBuilder), Step::VerdictColumn.number())
}

#[test]
fn every_steps_recorded_verdict_is_its_verdict() -> Result<(), Failure> {
    let database = Database::create("schema_mark_steps")?;
    run(async {
        let pool = PgPool::connect(database.url()).await?;
        migrator(Step::migrations()).run(&pool).await?;
        let recorded = recorded(database.url()).await?;
        for step in Step::each() {
            let read = verdict(&recorded, step.number());
            if read.as_deref() != Some(step.compat().word()) {
                return Err(Failure::unequal("the verdict this step records", &step.compat().word(), &read).within(&step.number()));
            }
        }
        Ok(())
    })
}

#[test]
fn every_keys_and_seeds_recorded_verdict_is_compatible() -> Result<(), Failure> {
    for (name, migrations) in [
        ("schema_mark_keys", engine::keys::KeyStore::migrations()),
        ("schema_mark_seeds", engine::seeds::migrations()),
    ] {
        let database = Database::create(name)?;
        run(async {
            let pool = PgPool::connect(database.url()).await?;
            migrator(migrations).run(&pool).await?;
            for (version, read) in recorded(database.url()).await? {
                if read.as_deref() != Some(Compat::Compatible.word()) {
                    return Err(Failure::unequal("the verdict this step records", &Compat::Compatible.word(), &read).within(&(name, version)));
                }
            }
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn a_description_beginning_with_the_breaking_word_does_not_change_a_compatible_verdict() -> Result<(), Failure> {
    let database = Database::create("schema_mark_description")?;
    run(async {
        let (url, later) = (database.url(), past_last()?);
        let extra = added(later, "breaking: a step that only adds a table", &Compat::Compatible);
        let moving = migrator(Step::migrations().into_iter().chain([extra]).collect());
        engine_at(url).await?.apply(&moving).await.map_err(|refusal| Failure::from(refusal).within("applying the marked compatible step"))?;
        let read = verdict(&recorded(url).await?, later);
        if read.as_deref() != Some(Compat::Compatible.word()) {
            return Err(Failure::unequal("the verdict of a compatible step whose description begins with the breaking word", &Compat::Compatible.word(), &read));
        }
        // The build that does not hold the step reads its column, never its description, and runs beside it.
        engine_at(url).await?.migrate().await.map_err(|refusal| Failure::from(refusal).within("a build beside the marked compatible step"))?;
        Ok(())
    })
}

#[test]
fn a_recorded_verdict_round_trips_through_its_column() -> Result<(), Failure> {
    let database = Database::create("schema_mark_round_trip")?;
    run(async {
        let (url, later) = (database.url(), past_last()?);
        let extra = added(later, "a step that removes a table", &Compat::Breaking);
        let moving = migrator(Step::migrations().into_iter().chain([extra]).collect());
        engine_at(url).await?.apply(&moving).await?;
        let read = verdict(&recorded(url).await?, later);
        if read.as_deref() != Some(Compat::Breaking.word()) {
            return Err(Failure::unequal("the verdict a breaking step's row records", &Compat::Breaking.word(), &read));
        }
        match engine_at(url).await?.migrate().await {
            Err(Refusal::MigrationBreaking(_step)) => Ok(()),
            other => Err(Failure::unequal("a build beside the breaking step", &"MigrationBreaking", &other)),
        }
    })
}
