//! Postgres's own row-level security under the walls (design.md E6; defects row 127; founder, 2026-12-17: "ok. RLS must be very
//! enforced."). The engine of these checks is a product's own login, which owns its database and is no superuser, as on a host: the
//! server never holds a superuser to a policy, so a check under the tests' own login proves nothing of one.

use crate::common::{Failure, Mounting as _, World, rows, run};
use crate::wall_keys::{booted, database, engine};
use base::id::{self, Uuid};
use base::mark::Read;
use engine::logins;
use engine::refusal::Refusal;
use engine::schema::{Statement, Step};
use engine::walls::Holds;
use engine::writer::Clock;
use fixture::lane::outside_count;
use record::start::Start;
use sea_query::{Alias, TableName, TableRef};
use std::collections::BTreeMap;
use store::record::start::StartColumn;
use support::database::Database;
use zeroize::Zeroizing;

/// A product's live database, owned by the product's login and dropped with this value: its address by the tests' own login, a
/// superuser, is the database's, and by the product's login is `login`.
#[derive(Debug)]
struct Owned {
    database: Database,
    login: String,
}

fn owned() -> Result<Owned, Failure> {
    let (product, password) = (id::issue(), Zeroizing::new([7_u8; 32]));
    let name = logins::Database::Live.name(product);
    let database = Database::named(&name)?;
    let (server, _name) = database.url().rsplit_once('/').ok_or_else(|| Failure::missing("database name", "the database's address"))?;
    let (_login, place) = server.rsplit_once('@').ok_or_else(|| Failure::missing("login", "the database's address"))?;
    let login = format!("postgres://{}:{}@{place}/{name}", logins::role(product), logins::typed(&password).as_str());
    run(async {
        let mut host = logins::open(server).await?;
        let _made = logins::create(&mut host, product, &password).await?;
        Ok(logins::hand(&mut host, product, logins::Database::Live).await?)
    })?;
    Ok(Owned { database, login })
}

/// The name of every table the schema makes, with the step that makes it.
fn tables() -> Result<Vec<(Step, String)>, Failure> {
    let mut named = Vec::new();
    for step in Step::each() {
        if let Statement::Create(table) = step.statement() {
            match table.get_table_name() {
                Some(TableRef::Table(TableName(_schema, name), _alias)) => named.push((step, name.to_string())),
                other => return Err(Failure::unequal("the name of the table a step makes", "a plain name", &other).within(&step.number())),
            }
        }
    }
    Ok(named)
}

#[test]
fn enforced_a_statement_with_no_wall_set_reads_no_row_of_any_table() -> Result<(), Failure> {
    let record = owned()?;
    run(async {
        let keys = database().await?;
        let walls = engine(&record.login, &keys).await?;
        let (mut a, mut b) = (World::mounting(), World::mounting());
        let _writers = (booted(&walls, &mut a).await?, booted(&walls, &mut b).await?);
        let mut held_somewhere = 0_i64;
        for (step, table) in tables()? {
            let held = outside_count(record.database.url(), Alias::new(table.as_str())).await?;
            let seen = outside_count(&record.login, Alias::new(table.as_str())).await?;
            // The list of the founded walls is the one table read with no wall set: the two projects and the two walls.
            let want = if step == Step::FoundedWalls { 4 } else { 0 };
            if seen != want {
                return Err(Failure::unequal("the rows the product's login reads with no wall set", &want, &seen).within(&(&table, held)));
            }
            held_somewhere = held_somewhere.checked_add(held).ok_or(Failure::overflow("a count of rows"))?;
        }
        if held_somewhere > 4 { Ok(()) } else { Err(Failure::unequal("the rows the tables hold, so the check proves something", "more than 4", &held_somewhere)) }
    })
}

#[test]
fn correct_the_engine_as_the_products_login_writes_reads_and_reopens_its_walls() -> Result<(), Failure> {
    let record = owned()?;
    run(async {
        let keys = database().await?;
        let walls = engine(&record.login, &keys).await?;
        let (mut a, mut b) = (World::mounting(), World::mounting());
        let (writer_a, writer_b) = (booted(&walls, &mut a).await?, booted(&walls, &mut b).await?);
        let _closed_a = writer_a.close().await?;
        let _closed_b = writer_b.close().await?;
        let again = engine(&record.login, &keys).await?;
        let mut opened = 0_usize;
        for done in again.reopen_all(&Clock::System).await? {
            let writer = done.writer().map_err(Clone::clone)?;
            let units: Vec<Start<Read>> = rows(&again, writer, StartColumn::Table).await?;
            if units.is_empty() || units.iter().any(|unit| unit.wall() != writer.wall()) {
                return Err(Failure::unequal("the wall of the units a reopened wall reads", &writer.wall(), &units));
            }
            if writer.wall() == a.wall {
                let _unit = a.began(writer, World::sides(true, true), 0, "a unit started after the restart").await?;
            }
            opened = opened.checked_add(1).ok_or(Failure::overflow("a count of walls"))?;
        }
        if opened == 4 { Ok(()) } else { Err(Failure::unequal("the walls reopened, the two projects and the two walls", &4_i32, &opened)) }
    })
}

#[test]
fn correct_a_founded_wall_the_key_service_does_not_list_is_named_and_never_passed_over() -> Result<(), Failure> {
    let record = owned()?;
    run(async {
        let keys = database().await?;
        let walls = engine(&record.login, &keys).await?;
        let mut world = World::mounting();
        let writer = booted(&walls, &mut world).await?;
        let _closed = writer.close().await?;
        // The same record beside a key database that holds nothing, as one lost or named wrongly is.
        let beside = engine(&record.login, &database().await?).await?;
        let mut came: BTreeMap<Uuid, Result<(), Refusal>> = BTreeMap::new();
        for done in beside.reopen_all(&Clock::System).await? {
            let _once = came.insert(done.wall(), done.writer().map(|_writer| ()).map_err(Clone::clone));
        }
        let want = BTreeMap::from([(world.project, Err(Refusal::WallKeyUnavailable)), (world.wall, Err(Refusal::WallKeyUnavailable))]);
        if came != want {
            return Err(Failure::unequal("the walls beside an empty key database", &want, &came));
        }
        for (wall, holds) in beside.holding(world.attribute).await? {
            match holds {
                Holds::Unreadable => {}
                Holds::Stated(_) | Holds::Silent => return Err(Failure::unequal("a wall read without its key", "Unreadable", &holds).within(&wall)),
            }
        }
        match beside.foundings().await {
            Err(Refusal::WallKeyUnavailable) => Ok(()),
            other => Err(Failure::unrefused(&Refusal::WallKeyUnavailable, &other).within("the founding acts beside an empty key database")),
        }
    })
}

#[test]
fn compatibility_the_row_security_step_is_breaking_and_every_table_has_its_policy() -> Result<(), Failure> {
    let security = Step::RowSecurity.migration();
    if Step::RowSecurity.compat() != engine::migrate::Compat::Breaking {
        return Err(Failure::unequal("the verdict of the step after which an engine that names no wall reads nothing", &engine::migrate::Compat::Breaking, &Step::RowSecurity.compat()));
    }
    for (step, table) in tables()? {
        // A table made before the step has its policy in it; one made after carries its own.
        let sql = if step.number() < Step::RowSecurity.number() { security.sql.as_str().to_owned() } else { step.migration().sql.as_str().to_owned() };
        for part in ["ENABLE ROW LEVEL SECURITY", "FORCE ROW LEVEL SECURITY"] {
            if !sql.contains(&format!("ALTER TABLE \"{table}\" {part}")) {
                return Err(Failure::missing(part, &sql).within(&(step.number(), &table)));
            }
        }
        if !sql.contains(&format!("of_the_wall ON \"{table}\" USING")) {
            return Err(Failure::missing("policy of the wall", &sql).within(&(step.number(), &table)));
        }
    }
    Ok(())
}
