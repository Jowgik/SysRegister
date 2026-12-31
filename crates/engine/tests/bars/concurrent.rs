//! Concurrency (bar 9): real competing callers, tasks lined up behind a barrier, 20 rounds. A wall's one writer applies their
//! commands one at a time, so the outcome is one or the other and never both, no write is lost or doubled, and no
//! database error (a deadlock 40P01, a lock timeout, a serialization failure) comes back. Two walls run in parallel, each
//! in its own order.

use crate::common::{Failure, Mounting as _, World, count, lane, one, rows, run};
use engine::outcome::Outcome;
use engine::writer::{Clock, Writer};
use record::start::Start;
use store::record::start::StartColumn;
use record::state::VersionRow;
use store::record::state::VersionColumn;
use record::value::HoldingRow;
use store::record::value::HoldingColumn;
use std::collections::BTreeSet;
use std::sync::Arc;
use tokio::sync::Barrier;
use tokio::task::JoinHandle;
use engine::cause::Cause;


async fn all(handles: Vec<JoinHandle<Result<Vec<Outcome>, Failure>>>) -> Result<Vec<Outcome>, Failure> {
    let mut outcomes = Vec::new();
    for handle in handles {
        outcomes.extend(handle.await??);
    }
    Ok(outcomes)
}

fn starts(world: World, writer: Writer, how_many: usize) -> JoinHandle<Result<Vec<Outcome>, Failure>> {
    tokio::spawn(async move {
        let mut outcomes = Vec::new();
        for _n in 0..how_many {
            let command = world.start(World::sides(true, true))?.0;
            outcomes.push(writer.apply(command).await?);
        }
        Ok(outcomes)
    })
}

#[test]
fn concurrent_many_callers_on_one_wall_lose_no_write_and_double_none() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let handles: Vec<JoinHandle<Result<Vec<Outcome>, Failure>>> = (0_i32..8_i32).map(|_n| starts(world.clone(), writer.clone(), 40)).collect();
        let outcomes = all(handles).await?;
        if outcomes.len() != 320 || !outcomes.iter().all(|outcome| matches!(outcome, Outcome::Applied(_))) {
            return Err(Failure::unequal("the outcomes of 320 commands, with no deadlock, lock timeout or lost write", "320 applied", &outcomes));
        }
        let sizes = [
            count(&lane.walls, &writer, StartColumn::Table).await?,
            count(&lane.walls, &writer, VersionColumn::Table).await?,
            count(&lane.walls, &writer, store::transaction::Column::Table).await?,
            count(&lane.walls, &writer, store::trigger::Column::Table).await?,
        ];
        let moves = i64::try_from(world.moves_to_valued_kinds().await?.len())?;
        let acts = 323_i64.checked_add(moves).ok_or(Failure::overflow("a count of acts"))?;
        let wanted = [322, 322, acts, acts];
        if sizes != wanted {
            // 320 starts, the treasury and the first agent the founding act starts; the first command starts no unit; each move the boot
            // makes to a kind of a unit that holds value is a transaction and a trigger more.
            return Err(Failure::unequal("the units, versions, transactions and triggers", &wanted, &sizes));
        }
        Ok(())
    })
}

#[test]
fn concurrent_callers_on_one_unit_are_given_one_order() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let unit = world.began(&writer, World::sides(true, true), 0, "the start").await?;
        let handles: Vec<JoinHandle<Result<Vec<Outcome>, Failure>>> = (0_i32..8_i32)
            .map(|_n| {
                let (world, writer) = (world.clone(), writer.clone());
                tokio::spawn(async move {
                    let mut outcomes = Vec::new();
                    for _step in 0_i32..25_i32 {
                        outcomes.push(writer.apply(world.change(unit, 1)?).await?);
                    }
                    Ok(outcomes)
                })
            })
            .collect();
        let outcomes = all(handles).await?;
        if !outcomes.iter().all(|outcome| matches!(outcome, Outcome::Applied(_))) {
            return Err(Failure::unequal("the outcomes of 200 changes", "each applied", &outcomes));
        }
        let all_versions: Vec<VersionRow<base::mark::Read>> = rows(&lane.walls, &writer, VersionColumn::Table).await?;
        let versions: Vec<&VersionRow<base::mark::Read>> = all_versions.iter().filter(|version| version.unit() == unit).collect();
        let numbers: BTreeSet<i64> = versions.iter().map(|version| version.version()).collect();
        let wanted: BTreeSet<i64> = (1..=201).collect();
        if versions.len() != 201 || numbers != wanted {
            return Err(Failure::unequal("the versions of 200 changes and their numbers, one order 1 to 201", &(201, &wanted), &(versions.len(), &numbers)));
        }
        let all_lines: Vec<HoldingRow<base::mark::Read>> = rows(&lane.walls, &writer, HoldingColumn::Table).await?;
        let lines: Vec<&HoldingRow<base::mark::Read>> = all_lines.iter().filter(|line| line.unit() == unit).collect();
        let balances: BTreeSet<i64> = lines.iter().map(|line| line.balance()).collect();
        let counted: BTreeSet<i64> = (1..=200).collect();
        if lines.len() == 200 && balances == counted {
            Ok(())
        } else {
            Err(Failure::unequal("the lines and their balances, no update lost or doubled", &(200_i32, &counted), &(lines.len(), &balances)))
        }
    })
}

#[test]
fn concurrent_eight_callers_spend_a_balance_of_three_in_twenty_rounds_and_exactly_three_are_applied() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let mut units = Vec::new();
        for round in 0_i32..20_i32 {
            let unit = world.began(&writer, World::sides(false, true), 3, "a balance of three").await?;
            units.push(unit);
            let gate = Arc::new(Barrier::new(8));
            let handles: Vec<JoinHandle<Result<Vec<Outcome>, Failure>>> = (0_i32..8_i32)
                .map(|_n| {
                    let (world, writer, gate) = (world.clone(), writer.clone(), Arc::clone(&gate));
                    tokio::spawn(async move {
                        let command = world.change(unit, -1)?;
                        let _leader = gate.wait().await;
                        Ok(vec![writer.apply(command).await?])
                    })
                })
                .collect();
            let outcomes = all(handles).await?;
            let applied_count = outcomes.iter().filter(|outcome| matches!(outcome, Outcome::Applied(_))).count();
            let refused_count = outcomes
                .iter()
                .filter(|outcome| match outcome {
                    Outcome::Refused(done) => done.cause() == Cause::Record(record::refusal::Refusal::HoldingBelowZero),
                    Outcome::Repeated(done) => done.cause() == Cause::Record(record::refusal::Refusal::HoldingBelowZero),
                    Outcome::Applied(_) | Outcome::Unproven(_) => false,
                })
                .count();
            if applied_count != 3 || refused_count != 5 {
                return Err(Failure::unequal("the commands applied and refused", &(3, 5), &(applied_count, refused_count)).within(&("round", round)));
            }
        }
        let lines: Vec<HoldingRow<base::mark::Read>> = rows(&lane.walls, &writer, HoldingColumn::Table).await?;
        for unit in units {
            let own: BTreeSet<i64> = lines.iter().filter(|line| line.unit() == unit).map(HoldingRow::balance).collect();
            let wanted: BTreeSet<i64> = (0..=3).collect();
            if own != wanted {
                return Err(Failure::unequal("the balances a unit went through, once each", &wanted, &own));
            }
        }
        Ok(())
    })
}

#[test]
fn concurrent_two_walls_apply_in_parallel_each_in_its_own_order_and_never_into_the_other() -> Result<(), Failure> {
    run(async {
        let (mut a, mut b) = (World::mounting(), World::mounting());
        let lane = lane().await?;
        let writer_a = lane.found(&mut a, Clock::System).await?;
        let writer_b = lane.found(&mut b, Clock::System).await?;
        (a.wall, b.wall) = (writer_a.wall(), writer_b.wall());
        a.boot(&writer_a).await?;
        b.boot(&writer_b).await?;
        let mut handles: Vec<JoinHandle<Result<Vec<Outcome>, Failure>>> = Vec::new();
        for _n in 0_i32..8_i32 {
            handles.push(starts(a.clone(), writer_a.clone(), 25));
            handles.push(starts(b.clone(), writer_b.clone(), 25));
        }
        let outcomes = all(handles).await?;
        if outcomes.len() != 400 || !outcomes.iter().all(|outcome| matches!(outcome, Outcome::Applied(_))) {
            return Err(Failure::unequal("the outcomes of 400 commands", "400 applied", &outcomes));
        }
        let units_a: Vec<Start<base::mark::Read>> = rows(&lane.walls, &writer_a, StartColumn::Table).await?;
        let units_b: Vec<Start<base::mark::Read>> = rows(&lane.walls, &writer_b, StartColumn::Table).await?;
        let in_a = units_a.iter().filter(|start| start.wall() == a.wall).count();
        let in_b = units_b.iter().filter(|start| start.wall() == b.wall).count();
        if in_a == 201 && in_b == 201 && units_a.len() == 201 && units_b.len() == 201 {
            Ok(())
        } else {
            // 200 starts and the first agent the founding act starts; the first command starts no unit; the three moves to the kinds of a
            // unit that holds value are three transactions and triggers more.
            Err(Failure::unequal("the units in wall a and in wall b, and the rows each wall reads", &(201_i32, 201_i32, 201_i32, 201_i32), &(in_a, in_b, units_a.len(), units_b.len())))
        }
    })
}
