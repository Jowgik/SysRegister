//! The attempts table (founder-rulings.md#identity-agent-permission, Decided 2026-11-15c): an unproven attempt stays no
//! transaction, and the writer counts it by its refusal and writes one row for each refusal that had any, with the count and the
//! first and the last time since the row before, with its next batch that writes an act, or on its timer of one minute when no
//! such batch comes. The table is tagged, outside the sealed record, read by no decision, and holds no payload, no reason and no
//! custom key. Every wall here but one runs on `Clock::Hand`: its timer is struck by hand, so no check waits a minute and no
//! minute writes the counts while a check of the batch runs.

use crate::common::{Failure, Mounting as _, Lane, World, applied, founded, ok, one, refused, run};
use base::id::{self, Uuid};
use engine::attempts::{AttemptColumn, AttemptRow, Audited};
use engine::bind::Param;
use engine::cause::Cause;
use engine::command::Command;
use engine::outcome::Outcome;
use engine::refusal::Refusal;
use engine::schema::Step;
use engine::writer::{Clock, Writer};
use record::refusal::Refusal as RecordRefusal;
use sea_query::{Expr, ExprTrait, Iden, PostgresQueryBuilder, Query};
use sqlx::postgres::PgPoolOptions;
use store::stored::{Cell, Stored};
use trigger::key::{KeyNamed, OriginKey};
use trigger::refusal::Refusal as TriggerRefusal;

const FORGED: TriggerRefusal = TriggerRefusal::ProofDoesNotMatch;
const UNKNOWN: TriggerRefusal = TriggerRefusal::KeyUnknown;
const OVERDRAW: Cause = Cause::Record(RecordRefusal::HoldingBelowZero);

/// A wall of `world` as `one` makes it (founded, its declarations, its treasury), on the hand-struck clock.
async fn on_hand(world: &mut World) -> Result<(Lane, Writer), Failure> {
    let (lane, writer) = founded(world, Clock::Hand).await?;
    world.boot(&writer).await?;
    ok(writer.apply(world.opens_treasury()?).await, "the second command starts the treasury")?;
    Ok((lane, writer))
}

/// A command whose proof is made with a secret the origin never held: refused `ProofDoesNotMatch` (JG411). It starts a unit, so
/// the signer has the one operation's action to name before the writer proves the trigger; a command that calls no operation is
/// refused at signing with `ActionNotOperation`, never reaching the proof.
fn forged(world: &World) -> Result<Command, Failure> {
    let start = world.valued_starting(World::sides(true, true))?;
    Ok(Command::new(world.received_with(world.forged_key()?)?, String::from("a forged ask"), Vec::new())?.starting(start))
}

/// A command signed by a key the wall does not hold: refused `KeyUnknown` (JG405). It starts a unit, for the reason `forged` gives.
fn unknown(world: &World) -> Result<Command, Failure> {
    let key = OriginKey::new(|named| match named { KeyNamed::Origin => world.origin, KeyNamed::Id => id::issue(), KeyNamed::Agent => world.agent }, &world.secret)?;
    let start = world.valued_starting(World::sides(true, true))?;
    Ok(Command::new(world.received_with(key)?, String::from("an ask under an unknown key"), Vec::new())?.starting(start))
}

/// The command must be unproven by `refusal`.
async fn unproven(writer: &Writer, command: Command, refusal: TriggerRefusal) -> Result<(), Failure> {
    match writer.apply(command).await {
        Ok(Outcome::Unproven(got)) if got == refusal => Ok(()),
        other => Err(Failure::unrefused(&refusal, &other).within("a command unproven")),
    }
}

/// The attempts table as the audit reads it.
async fn audited(lane: &Lane, writer: &Writer) -> Result<Audited, Failure> {
    Ok(lane.walls.attempts(writer).await?)
}

/// The one held row of `refusal`.
fn row_of(audit: &Audited, refusal: &TriggerRefusal) -> Result<AttemptRow<base::mark::Read>, Failure> {
    let rows: Vec<&AttemptRow<base::mark::Read>> = audit.held().iter().filter(|row| row.refusal() == *refusal).collect();
    match rows.as_slice() {
        [only] => Ok((*only).clone()),
        other => Err(Failure::unequal("the rows of a refusal, one", refusal, other)),
    }
}

/// The row must count `count` attempts, its times within `after` and `before` and in order.
fn holds(row: &AttemptRow<base::mark::Read>, count: i64, after: i64, before: i64) -> Result<(), Failure> {
    if row.count() == count && after <= row.first() && row.first() <= row.last() && row.last() <= before {
        Ok(())
    } else {
        Err(Failure::unequal("the count of attempts and the times they are between", &(count, after, before), row))
    }
}

#[test]
fn audited_forged_claims_of_a_wall_give_one_row_per_refusal_with_its_count_and_times_after_the_next_batch() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = on_hand(&mut world).await?;
        let before = applied(writer.apply(world.start(World::sides(true, true))?.0).await, "a proven start before the attempts")?;
        for _attempt in 0_i32..3_i32 {
            unproven(&writer, forged(&world)?, FORGED).await?;
        }
        for _attempt in 0_i32..2_i32 {
            unproven(&writer, unknown(&world)?, UNKNOWN).await?;
        }
        // No batch wrote an act since: the counts are in memory, and the table holds nothing.
        let waiting = audited(&lane, &writer).await?;
        if !waiting.held().is_empty() || !waiting.failing().is_empty() {
            return Err(Failure::unequal("the attempts rows before a batch wrote an act", "none", &waiting));
        }
        let after = applied(writer.apply(world.start(World::sides(true, true))?.0).await, "a proven start after the attempts")?;
        let audit = audited(&lane, &writer).await?;
        if audit.held().len() != 2 || !audit.failing().is_empty() {
            return Err(Failure::unequal("the attempts rows, one per refusal, all holding their tag", &2, &audit));
        }
        let proof = row_of(&audit, &FORGED)?;
        let key = row_of(&audit, &UNKNOWN)?;
        holds(&proof, 3, before.time(), after.time())?;
        holds(&key, 2, proof.last(), after.time())?;
        // Since the row before: an attempt after the batch is a row of its own, with the next batch.
        unproven(&writer, forged(&world)?, FORGED).await?;
        let later = applied(writer.apply(world.start(World::sides(true, true))?.0).await, "the next proven start")?;
        let next = audited(&lane, &writer).await?;
        let proofs: Vec<&AttemptRow<base::mark::Read>> = next.held().iter().filter(|row| row.refusal() == FORGED).collect();
        let [first, second] = proofs.as_slice() else {
            return Err(Failure::unequal("the rows of a forged claim's refusal", &(2, FORGED), &proofs));
        };
        let (earlier, newer) = if first.first() <= second.first() { (*first, *second) } else { (*second, *first) };
        holds(earlier, 3, before.time(), after.time())?;
        holds(newer, 1, after.time(), later.time())?;
        if next.held().len() == 3 { Ok(()) } else { Err(Failure::unequal("the attempts rows", &3_i32, &next)) }
    })
}

#[test]
fn load_a_flood_of_n_forged_claims_writes_one_row_per_refusal_not_n_rows() -> Result<(), Failure> {
    const FLOOD: i64 = 300;
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = on_hand(&mut world).await?;
        let before = applied(writer.apply(world.start(World::sides(true, true))?.0).await, "a proven start before the flood")?;
        // Sent together, so the writer takes them in batches of many, as a flood comes.
        let mut answers = Vec::new();
        for _attempt in 0..FLOOD {
            answers.push(writer.submit(forged(&world)?).await?);
        }
        for answer in answers {
            match answer.await.map_err(|_lost| Refusal::AnswerLost)? {
                Ok(Outcome::Unproven(FORGED)) => {}
                other => return Err(Failure::unrefused(&FORGED, &other).within("a forged claim of the flood, unproven")),
            }
        }
        let after = applied(writer.apply(world.start(World::sides(true, true))?.0).await, "a proven start after the flood")?;
        let audit = audited(&lane, &writer).await?;
        let [only] = audit.held() else {
            return Err(Failure::unequal("the attempts rows after a flood of forged claims", &1, &audit).within(&FLOOD));
        };
        if only.refusal() != FORGED {
            return Err(Failure::unequal("the refusal of the attempts row", &FORGED, &only.refusal()));
        }
        holds(only, FLOOD, before.time(), after.time())
    })
}

#[test]
fn audited_the_timer_writes_the_counts_when_no_batch_comes_and_is_struck_by_hand_only_on_the_hand_clock() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = founded(&mut world, Clock::Hand).await?;
        world.boot(&writer).await?;
        let before = applied(writer.apply(world.start(World::sides(true, true))?.0).await, "a proven start before the attempts")?;
        for _attempt in 0_i32..2_i32 {
            unproven(&writer, forged(&world)?, FORGED).await?;
        }
        let waiting = audited(&lane, &writer).await?;
        if !waiting.held().is_empty() {
            return Err(Failure::unequal("the attempts rows before the minute and before a batch", "none", &waiting));
        }
        // The minute comes and no batch came: the timer writes the counts in a transaction of its own.
        writer.minute().await?;
        let audit = audited(&lane, &writer).await?;
        let [only] = audit.held() else {
            return Err(Failure::unequal("the attempts rows after the minute", &1, &audit));
        };
        if only.refusal() != FORGED {
            return Err(Failure::unequal("the refusal of the attempts row", &FORGED, &only.refusal()));
        }
        holds(only, 2, before.time(), i64::MAX)?;
        // A minute with nothing counted writes nothing.
        writer.minute().await?;
        let quiet = audited(&lane, &writer).await?;
        if quiet.held().len() != 1 {
            return Err(Failure::unequal("the attempts rows after a minute with no attempt", &1, &quiet));
        }
        // A writer that is closed writes the counts it holds before it ends.
        unproven(&writer, unknown(&world)?, UNKNOWN).await?;
        let _unheard = writer.close().await?;
        let closed = audited(&lane, &writer).await?;
        holds(&row_of(&closed, &UNKNOWN)?, 1, only.last(), i64::MAX)?;
        // Beside it: a writer on the system clock takes no minute by hand; its timer is the minute itself.
        let mut other = World::mounting();
        let (_lane, system) = one(&mut other).await?;
        match system.minute().await {
            Err(Refusal::TimerNotByHand) => Ok(()),
            got => Err(Failure::unrefused(&Refusal::TimerNotByHand, &got).within("a minute struck by hand on the system clock")),
        }
    })
}

#[test]
fn enforced_an_attempts_row_whose_tag_is_changed_around_the_engine_is_named_by_the_audit_and_holds_nothing_out() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = on_hand(&mut world).await?;
        unproven(&writer, forged(&world)?, FORGED).await?;
        let _after = applied(writer.apply(world.start(World::sides(true, true))?.0).await, "a proven start writes the count")?;
        let written = row_of(&audited(&lane, &writer).await?, &FORGED)?;
        // The count is changed outside the engine, as the master login can: the row's tag no longer holds.
        let (sql, values) = Query::update()
            .table(AttemptColumn::Table)
            .value(AttemptColumn::Count, Expr::val(Cell::Int(1_000).value()))
            .and_where(Expr::col(AttemptColumn::Refusal).eq(Expr::val(Cell::Int(FORGED.number()).value())))
            .build(PostgresQueryBuilder);
        let pool = PgPoolOptions::new().max_connections(1).connect(&lane.url).await?;
        let mut query = sqlx::query(engine::store::Prepared::checked(sql));
        for value in values.0 {
            query = Param::of(value)?.bind(query);
        }
        let changed = query.execute(&pool).await?.rows_affected();
        pool.close().await;
        if changed != 1 {
            return Err(Failure::unequal("the rows the tampering touched", &1, &changed));
        }
        let audit = audited(&lane, &writer).await?;
        let [named] = audit.failing() else {
            return Err(Failure::unequal("the rows named failing, the changed one", &1, &audit));
        };
        if !audit.held().is_empty() || named.refusal() != FORGED || named.count() != 1_000 || named.first() != written.first() || named.last() != written.last() {
            return Err(Failure::unequal("the one row the audit names, the changed row with 1,000 attempts", &written, &audit));
        }
        // The table is read by no decision: the writer's own audit holds nothing out for it, and the wall writes.
        let held = writer.restore().await?;
        if !held.is_empty() {
            return Err(Failure::unequal("what a changed attempts row holds out", "nothing", &held));
        }
        let _written = applied(writer.apply(world.start(World::sides(true, true))?.0).await, "a proven start after the tampering")?;
        Ok(())
    })
}

/// What a wall answers to a proven start and a proven overdraw, as the caller sees it: applied, then refused by `OVERDRAW`.
async fn answers(world: &World, writer: &Writer) -> Result<(), Failure> {
    let unit = world.began(writer, World::sides(false, true), 0, "a unit that may not owe").await?;
    let _refused = refused(writer.apply(world.change(unit, -5)?).await, &OVERDRAW, "an overdraw")?;
    Ok(())
}

#[test]
fn isolated_no_decision_changes_because_of_the_attempts_table() -> Result<(), Failure> {
    run(async {
        let (mut plain, mut flooded) = (World::mounting(), World::mounting());
        let (_plain_lane, plain_writer) = on_hand(&mut plain).await?;
        answers(&plain, &plain_writer).await?;
        let (lane, writer) = on_hand(&mut flooded).await?;
        for _attempt in 0_i32..5_i32 {
            unproven(&writer, forged(&flooded)?, FORGED).await?;
            unproven(&writer, unknown(&flooded)?, UNKNOWN).await?;
        }
        // The same proven commands after forged ones answer as on the wall that had none.
        answers(&flooded, &writer).await?;
        let audit = audited(&lane, &writer).await?;
        if row_of(&audit, &FORGED)?.count() != 5 || row_of(&audit, &UNKNOWN)?.count() != 5 {
            return Err(Failure::unequal("the attempts of each refusal", &5, &audit));
        }
        let held = writer.held().await?;
        if held.is_empty() { Ok(()) } else { Err(Failure::unequal("what the attempts hold out", "nothing", &held)) }
    })
}

#[test]
fn audited_an_attempts_row_holds_its_wall_refusal_count_and_times_and_no_payload_reason_or_custom_key() -> Result<(), Failure> {
    let columns: Vec<String> = AttemptRow::<base::mark::Read>::columns().iter().map(Iden::to_string).collect();
    if columns != ["wall", "refusal", "refusal_path", "attempt_count", "first_time", "last_time"] {
        return Err(Failure::unequal("the columns of an attempts row", &["wall", "refusal", "refusal_path", "attempt_count", "first_time", "last_time"], &columns));
    }
    let table: Vec<String> = AttemptRow::<base::mark::Read>::table().get_columns().iter().map(sea_query::ColumnDef::get_column_name).collect();
    if table != columns {
        return Err(Failure::unequal("the columns of the attempts table", &columns, &table));
    }
    let sql = Step::Attempts.statement().sql();
    if ["payload", "reason", "custom", "trigger", "agent", "origin", "command"].iter().any(|word| sql.contains(word)) {
        return Err(Failure::unequal("the attempts table", "no name of what an attempt carries", &sql));
    }
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = on_hand(&mut world).await?;
        unproven(&writer, forged(&world)?, FORGED).await?;
        let _after = applied(writer.apply(world.start(World::sides(true, true))?.0).await, "a proven start writes the count")?;
        let row = row_of(&audited(&lane, &writer).await?, &FORGED)?;
        let cells = row.cells()?;
        let wall: Uuid = writer.wall();
        if cells == [Cell::Id(wall), Cell::Int(FORGED.number()), Cell::Bytes(Vec::new()), Cell::Int(1), Cell::Time(row.first()), Cell::Time(row.last())] {
            Ok(())
        } else {
            Err(Failure::unequal("the cells of the row: its wall, its refusal, no path, one attempt and its two times", &row, &cells))
        }
    })
}
