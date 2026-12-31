//! Atomicity (bar 7): a command applies whole or not at all. A refusal leaves no row of the attempt but the refused
//! transaction and its trigger; a failure of the database at its first step leaves no row at all and the writer takes the
//! next command. A failure after rows were written leaves none of them:
//! act.rs, `atomic_a_failure_in_a_later_round_leaves_no_row_of_the_series`.

use crate::common::{Failure, Mounting as _, World, count, denied, ok, one, run};
use engine::command::Command;
use engine::refusal::Refusal;
use engine::walls::Walls;
use engine::writer::Writer;
use store::record::fact::FactColumn;
use record::refusal::Refusal as RecordRefusal;
use store::record::start::StartColumn;
use store::record::state::VersionColumn;
use store::record::value::HoldingColumn;
use engine::cause::Cause;
use base::id::{self, Uuid};
use sea_query::Iden;
use sqlx::Connection;
use sqlx::postgres::PgConnection;

/// The trigger row `from` of `wall` copied by a superuser connection, around the engine, under the trigger id `taken`: one
/// INSERT that selects the row and writes it again with only its id changed.
async fn copy_a_trigger_under(url: &str, wall: Uuid, from: Uuid, taken: Uuid) -> Result<(), Failure> {
    let table = store::trigger::Column::Table.to_string();
    let (wall_column, id_column) = (store::trigger::Column::Wall.to_string(), store::trigger::Column::Id.to_string());
    // Every column the row holds, its tag among them: the copy keeps the first row's tag, which names the first id.
    let mut columns: Vec<String> = <trigger::Row<'static, base::mark::Read> as store::stored::Stored>::columns().iter().map(Iden::to_string).collect();
    columns.push(String::from(store::stored::shared::TAG));
    // An id is stored as its sixteen bytes.
    let bytes = |id: Uuid| format!("decode('{}', 'hex')", id.simple());
    let picked: Vec<String> = columns.iter().map(|column| if *column == id_column { bytes(taken) } else { column.clone() }).collect();
    let sql = format!("INSERT INTO {table} ({}) SELECT {} FROM {table} WHERE {wall_column} = {} AND {id_column} = {}", columns.join(", "), picked.join(", "), bytes(wall), bytes(from));
    let mut connection = PgConnection::connect(url).await?;
    let done = sqlx::query(engine::store::Prepared::checked(sql.clone())).execute(&mut connection).await?;
    if done.rows_affected() == 1 { Ok(()) } else { Err(Failure::unequal("the rows the statement wrote", &1_i32, &done.rows_affected()).within(&sql)) }
}

/// How many rows each table holds.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Sizes {
    units: i64,
    versions: i64,
    facts: i64,
    holdings: i64,
    paths: i64,
    transactions: i64,
    triggers: i64,
}

async fn sizes(walls: &Walls, writer: &Writer) -> Result<Sizes, Failure> {
    Ok(Sizes {
        units: count(walls, writer, StartColumn::Table).await?,
        versions: count(walls, writer, VersionColumn::Table).await?,
        facts: count(walls, writer, FactColumn::Table).await?,
        holdings: count(walls, writer, HoldingColumn::Table).await?,
        paths: count(walls, writer, store::transaction::path::Column::Table).await?,
        transactions: count(walls, writer, store::transaction::Column::Table).await?,
        triggers: count(walls, writer, store::trigger::Column::Table).await?,
    })
}

#[test]
fn atomic_a_refusal_leaves_no_row_of_the_attempt_but_the_refused_transaction_and_its_trigger() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let owes_nothing = World::sides(false, true);
        let shop = world.began(&writer, owes_nothing, 5, "the shop").await?;
        let till = world.began(&writer, World::sides(true, true), 0, "the till").await?;
        let before = sizes(&lane.walls, &writer).await?;
        // This command would move value and write a version for each unit, and then refuses at its last step.
        let sale = vec![world.path(3, shop, till)?, world.path(-3, till, shop)?];
        let command = world.command("a sale that overdraws", sale)?;
        denied(writer.apply(command).await, &Cause::Record(RecordRefusal::HoldingBelowZero), "the overdraw")?;
        let after = sizes(&lane.walls, &writer).await?;
        let one_more = |held: i64| held.checked_add(1).ok_or(Failure::overflow("a count of rows"));
        let expected = Sizes { transactions: one_more(before.transactions)?, triggers: one_more(before.triggers)?, ..before };
        if after == expected { Ok(()) } else { Err(Failure::unequal("the rows after a refused command, its transaction and its trigger more", &expected, &after)) }
    })
}

#[test]
fn atomic_a_failure_of_the_database_at_its_first_step_leaves_no_row_and_the_writer_goes_on() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let open = World::sides(true, true);
        let first_trigger = id::issue();
        let first = Command::new(world.claimed(world.origin_key()?, first_trigger, None)?, String::from("first"), Vec::new())?.starting(world.valued_starting(open.clone())?);
        ok(writer.apply(first).await, "the first command")?;
        // A trigger row put in around the engine under the id the next command's trigger takes: the writer is not told of it
        // (founder-rulings.md#trigger-and-action answers a retry it knows of from the record), so its trigger row, its first insert, is a
        // second of its id and the database refuses it; no other writer wrote, so the wall's tip stays the writer's own.
        let taken = id::issue();
        copy_a_trigger_under(&lane.url, world.wall, first_trigger, taken).await?;
        let again = Command::new(world.claimed(world.origin_key()?, taken, None)?, String::from("again"), Vec::new())?.starting(world.valued_starting(open.clone())?);
        let before = sizes(&lane.walls, &writer).await?;
        let state = Refusal::state("23505")?;
        match writer.apply(again).await {
            Err(Refusal::UniqueViolation(found)) if found == state => {}
            other => return Err(Failure::unrefused(&Refusal::UniqueViolation(state), &other).within("a trigger used twice")),
        }
        let after = sizes(&lane.walls, &writer).await?;
        if after != before {
            return Err(Failure::unequal("the rows after a failed command", &before, &after));
        }
        let _started = world.began(&writer, open, 0, "the next command, after the failure").await?;
        Ok(())
    })
}
